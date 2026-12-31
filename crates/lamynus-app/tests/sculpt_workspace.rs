// SPDX-License-Identifier: LGPL-2.1-or-later
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use lamynus_app::ui::MatrixApp;
use lamynus_core::model::Document;
use lamynus_scene::workspace::{DisplayMode, ViewId};

struct Window {
    app: MatrixApp,
    ctx: egui::Context,
}

impl Window {
    fn new() -> Self {
        Self::with_document(Document::new("Sculpt workspace"))
    }
    fn with_document(doc: Document) -> Self {
        let mut window = Self {
            app: MatrixApp::new(doc).unwrap(),
            ctx: egui::Context::default(),
        };
        for _ in 0..3 {
            window.frame(vec![]);
        }
        window
    }

    fn enter_sculpt(&mut self) -> egui::Rect {
        self.app.focus_command_editor();
        self.frame(vec![]);
        self.frame(vec![Event::Text("Sculpt".into())]);
        self.key(Key::Enter);
        self.frame(vec![]);
        self.app.view_rects[&ViewId::Perspective]
    }

    fn stroke(&mut self, start: Pos2, end: Pos2) {
        self.frame(vec![Event::PointerMoved(start)]);
        self.button(start, PointerButton::Primary, true);
        self.frame(vec![Event::PointerMoved(end)]);
        self.button(end, PointerButton::Primary, false);
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.frame_at(events, egui::vec2(1280., 720.))
    }

    fn frame_at(&mut self, events: Vec<Event>, size: egui::Vec2) -> egui::FullOutput {
        let mut output = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| self.app.show(ui),
        );
        output.textures_delta.clear();
        output
    }

    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, PointerButton::Primary, true);
        self.button(pos, PointerButton::Primary, false);
    }

    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    }
}

fn label(output: &egui::FullOutput, text: &str) -> Pos2 {
    label_in(output, text, egui::Rect::EVERYTHING)
}

fn label_in(output: &egui::FullOutput, text: &str, rect: egui::Rect) -> Pos2 {
    output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == text && rect.contains(t.pos) => {
                Some(t.pos + t.galley.size() * 0.5)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing visible label {text}"))
}

#[test]
fn sculpt_compass_tracks_local_axes_from_front_and_side_after_pan() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_local_compass)
        .unwrap()
        .join()
        .unwrap();
}

fn check_local_compass() {
    use lamynus_core::{
        geometry::{Geometry, Transform},
        model::Entity,
    };
    let mut doc = Document::new("rotated compass");
    let mut mesh = Entity::new(
        "Rotated sphere",
        Geometry::Mesh(lamynus_core::settings::sphere([0.; 3], 9., 24).unwrap()),
        None,
    );
    // Local X points along world +Y, local Y along world -X.
    mesh.placement = Transform([
        [0., -0.5, 0., 4.],
        [2., 0., 0., 7.],
        [0., 0., 3., 0.],
        [0., 0., 0., 1.],
    ]);
    doc.entities.insert(mesh.id, mesh);
    let mut w = Window::with_document(doc);
    let canvas = w.enter_sculpt();
    let origin = egui::pos2(canvas.left() + 48., canvas.bottom() - 53.);
    for (eye, end_on, horizontal, dx, toward) in [
        ([1000., 960., 0.], "X", "Y", -30., false),
        ([1040., 1000., 0.], "Y", "X", 30., false),
        ([1000., 1040., 0.], "X", "Y", 30., true),
    ] {
        let cam = &mut w
            .app
            .controller
            .workspace
            .views
            .get_mut(&ViewId::Perspective)
            .unwrap()
            .camera;
        cam.eye = eye;
        cam.target = [1000., 1000., 0.];
        cam.up = [0., 0., 1.];
        cam.revision += 1;
        let out = w.frame(vec![]);
        assert!(canvas.contains(label(&out, "Mesh axes")));
        let center_dot = out.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Circle(c) if (c.radius - 2.).abs() < 0.01 && c.center.distance(origin) < 1.));
        assert_eq!(center_dot, toward);
        for (axis, offset) in [
            (end_on, egui::vec2(-11., 11.)),
            (horizontal, egui::vec2(dx, 0.)),
            ("Z", egui::vec2(0., -30.)),
        ] {
            let point = label_in(&out, axis, canvas);
            assert!(point.distance(origin + offset) < 2., "{axis} at {point:?}");
        }
    }
}

#[test]
fn compass_clicks_choose_world_faces_over_a_rotated_mesh_without_sculpting() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_compass_clicks)
        .unwrap()
        .join()
        .unwrap();
}

fn check_compass_clicks() {
    use lamynus_core::{
        geometry::{Geometry, Transform},
        model::Entity,
    };
    use lamynus_scene::camera::{Projection, Viewport};
    let (s, c) = 35_f64.to_radians().sin_cos();
    let pivot = [4., 7., -2.];
    let placement = Transform([
        [1.2 * c, 0., 0.9 * s, pivot[0]],
        [0., 1.1, 0., pivot[1]],
        [-1.2 * s, 0., 0.9 * c, pivot[2]],
        [0., 0., 0., 1.],
    ]);
    let geometry = Geometry::Mesh(lamynus_core::settings::sphere([0.; 3], 12., 64).unwrap());
    let mut mesh = Entity::new("Tilted ellipsoid", geometry.clone(), None);
    mesh.placement = placement;
    let id = mesh.id;
    let mut doc = Document::new("Compass focus");
    doc.entities.insert(id, mesh);
    let mut w = Window::with_document(doc);
    let canvas = w.enter_sculpt();
    let camera = &mut w
        .app
        .controller
        .workspace
        .views
        .get_mut(&ViewId::Perspective)
        .unwrap()
        .camera;
    camera.target = pivot;
    camera.eye = [pivot[0], pivot[1] - 45., pivot[2]];
    camera.up = [0., 0., 1.];
    // Zoom in so the ellipsoid covers the controls, including the lower left corner.
    let projection = Projection::Orthographic {
        vertical_span_mm: 8.,
    };
    camera.projection = projection;
    camera.revision += 1;
    let out = w.frame(vec![]);
    let x = label_in(&out, "X", canvas);
    w.stroke(x, x + egui::vec2(45., -18.));
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    assert_eq!(
        w.app.controller.workspace.views[&ViewId::Perspective]
            .camera
            .eye,
        [4., -38., -2.]
    );

    let viewport = Viewport {
        origin: [canvas.left() as f64, canvas.top() as f64],
        size: [canvas.width() as f64, canvas.height() as f64],
    };
    for (axis, direction, right, up) in [
        ("X", [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]),
        ("Y", [0., -1., 0.], [1., 0., 0.], [0., 0., 1.]),
        ("Z", [0., 0., 1.], [1., 0., 0.], [0., 1., 0.]),
    ] {
        let p = label_in(&w.frame(vec![]), axis, canvas);
        w.click(p);
        let view = &w.app.controller.workspace.views[&ViewId::Perspective];
        let camera = &view.camera;
        assert_eq!(camera.target, pivot);
        assert_eq!(camera.projection, projection);
        assert_eq!((view.cplane.x, view.cplane.y), (right, up));
        assert_eq!(camera.up, up);
        for i in 0..3 {
            assert!(
                (camera.eye[i] - pivot[i] - 45. * direction[i]).abs() < 1e-8,
                "{axis}: {camera:?}"
            );
        }
        // Prove an off-center world-space corner has the same pixel position at
        // two depths, and the grid lines actually project horizontally and vertically.
        let pixel = |x: f64, y: f64, z: f64| {
            camera
                .project(
                    std::array::from_fn(|i| pivot[i] + x * right[i] + y * up[i] + z * direction[i]),
                    viewport,
                )
                .unwrap()
                .unwrap()
                .screen
        };
        let [x, y] = pixel(1., 1., 0.);
        assert_eq!(pixel(1., 1., 2.), [x, y]);
        assert_eq!(pixel(2., 1., 0.)[1], y);
        assert_eq!(pixel(1., 2., 0.)[0], x);
        assert!(pixel(2., 1., 0.)[0] > x && pixel(1., 2., 0.)[1] < y);
        assert_eq!(w.app.controller.coordinator().undo_len(), 0);
        assert_eq!(w.app.controller.document().entities[&id].geometry, geometry);
    }
    let near_compass = canvas.left_bottom() + egui::vec2(100., -60.);
    w.stroke(near_compass, near_compass + egui::vec2(40., -12.));
    assert_eq!(w.app.controller.coordinator().undo_len(), 1);
}

#[test]
fn snapped_sculpt_gpu_frames_match_the_three_standard_world_cameras() {
    use lamynus_app::gpu_viewport::scene_camera;
    use lamynus_render::{LayerPoint, Renderer};
    use lamynus_scene::{
        camera::{CPlanePreset, Camera},
        sculpt::focus_world_view,
        workspace::Workspace,
    };
    let Some(mut gpu) = Renderer::new() else {
        eprintln!("SKIP: no offscreen GPU adapter");
        return;
    };
    let markers = [
        ([7., 2., 4.], [1., 0., 0., 1.]),
        ([-5., -6., 3.], [0., 1., 0., 1.]),
        ([2., 4., -7.], [0., 0., 1., 1.]),
    ]
    .map(|(point, colour)| LayerPoint {
        point,
        colour,
        size: 1.,
    });
    let mut render = |camera: &Camera| {
        gpu.render_layers(&[], &[], &markers, scene_camera(camera), 128, 128)
            .unwrap()
    };
    let mut workspace = Workspace::new();
    let view = workspace.views.get_mut(&ViewId::Perspective).unwrap();
    // Match the framing of Lamynus's three standard ortho views at the origin.
    view.camera = Camera::perspective(
        [60., -80., 0.],
        [0.; 3],
        [0., 0., 1.],
        2. * (41_f64 / 200.).atan(),
    )
    .unwrap();
    let mut previous_pixels = None;
    for (preset, standard) in [
        (CPlanePreset::Right, ViewId::SideView),
        (CPlanePreset::Front, ViewId::ThroughFinger),
        (CPlanePreset::Top, ViewId::LookingDown),
    ] {
        focus_world_view(view, preset).unwrap();
        let actual = render(&view.camera);
        let reference = render(&Workspace::default_camera(standard));
        assert!(actual.painted_pixels() > 0);
        assert!(
            actual.pixels == reference.pixels,
            "{preset:?} differs from the CAD view"
        );
        assert!(previous_pixels.as_ref() != Some(&actual.pixels));
        previous_pixels = Some(actual.pixels);
    }
}

#[test]
fn sculpt_top_snap_converts_perspective_at_target_scale_and_allows_orbit() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let mut w = Window::new();
            let previous = w.app.controller.workspace.clone();
            let canvas = w.enter_sculpt();
            let out = w.frame(vec![]);
            assert!(canvas.contains(label(&out, "World axes")));
            let before = w.app.controller.workspace.views[&ViewId::Perspective]
                .camera
                .clone();
            w.click(label_in(&out, "Z", canvas));
            let after = &w.app.controller.workspace.views[&ViewId::Perspective].camera;
            assert_eq!(after.target, before.target);
            assert_eq!(after.up, [0., 1., 0.]);
            assert_eq!(after.eye[..2], before.target[..2]);
            let distance = (0..3)
                .map(|i| (before.eye[i] - before.target[i]).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!((after.eye[2] - before.target[2] - distance).abs() < 1e-8);
            use lamynus_scene::camera::Projection;
            let Projection::Perspective { vertical_fov_rad } = before.projection else {
                panic!("initial perspective")
            };
            let Projection::Orthographic { vertical_span_mm } = after.projection else {
                panic!("expected top view")
            };
            assert!(
                (vertical_span_mm - 2. * distance * (vertical_fov_rad / 2.).tan()).abs() < 1e-8
            );
            let snapped = after.clone();
            let start = canvas.center();
            let end = start + egui::vec2(40., 25.);
            w.frame(vec![Event::PointerMoved(start)]);
            w.button(start, PointerButton::Secondary, true);
            w.frame(vec![Event::PointerMoved(end)]);
            w.button(end, PointerButton::Secondary, false);
            let orbited = &w.app.controller.workspace.views[&ViewId::Perspective].camera;
            assert_ne!(orbited.eye, snapped.eye);
            assert_eq!(orbited.target, snapped.target);
            w.key(Key::Escape);
            assert_eq!(w.app.controller.workspace, previous);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn density_controls_change_real_geometry_and_keep_hierarchy_after_reopen() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::Geometry,
                model::Entity,
                sculpt_levels::{self, Levels},
            };
            let profile = (0..=12)
                .map(|j| {
                    let a = std::f64::consts::PI * j as f64 / 12.;
                    (6. * a.sin(), -6. * a.cos())
                })
                .collect::<Vec<_>>();
            let base = lamynus_core::settings::revolve_profile(&profile, 24).unwrap();
            let mut doc = Document::new("density");
            let e = Entity::new("Sphere", Geometry::Mesh(base.clone()), None);
            let id = e.id;
            doc.entities.insert(id, e);
            let mut w = Window::with_document(doc);
            let canvas = w.enter_sculpt();
            let initial = w.frame(vec![]);
            let history_positions = ["Undo", "Redo"].map(|name| label(&initial, name));
            let click = |w: &mut Window, text: &str| {
                let p = label(&w.frame(vec![]), text);
                w.click(p);
            };
            click(&mut w, "+");
            let start = std::time::Instant::now();
            while w.app.controller.coordinator().undo_len() == 0 {
                w.frame(vec![]);
                assert!(start.elapsed().as_secs() < 12, "subdivision did not commit");
            }
            let high = w.app.controller.document().entities[&id].geometry.clone();
            let Geometry::Mesh(m) = &high else { panic!() };
            assert_eq!(
                sculpt_levels::triangles(m).unwrap().len(),
                4 * sculpt_levels::triangles(&base).unwrap().len()
            );
            click(&mut w, "−");
            click(&mut w, "+");
            assert_eq!(w.app.controller.document().entities[&id].geometry, high);
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            click(&mut w, "−");
            let p = canvas.center();
            w.stroke(p, p + egui::vec2(26., 10.));
            assert_eq!(w.app.controller.coordinator().undo_len(), 2);
            let edited = w.app.controller.document().entities[&id].clone();
            assert_ne!(edited.geometry, high);
            let limits = Default::default();
            let bytes = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            let reopened = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
            assert_eq!(reopened.entities[&id].geometry, edited.geometry);
            let levels = Levels::decode(
                reopened.entities[&id].extension(sculpt_levels::SLOT),
                &limits,
            )
            .unwrap();
            assert_eq!(levels.lower.len(), 1);
            assert_ne!(levels.lower[0].mesh.vertices, base.vertices);
            w.app.controller.undo().unwrap();
            assert_eq!(w.app.controller.document().entities[&id].geometry, high);
            w.app.controller.redo().unwrap();
            assert_eq!(
                w.app.controller.document().entities[&id].geometry,
                edited.geometry
            );
            click(&mut w, "Create Dyntopo copy");
            let dynamic_ui = w.frame(vec![]);
            assert_eq!(
                ["Undo", "Redo"].map(|name| label(&dynamic_ui, name)),
                history_positions
            );
            assert_eq!(w.app.view_rects[&ViewId::Perspective], canvas);
            for (button, expected_entities) in [("Undo", 1), ("Redo", 2)] {
                click(&mut w, button);
                let start = std::time::Instant::now();
                while w.app.controller.history_worker_pending() {
                    w.frame(vec![]);
                    assert!(start.elapsed().as_secs() < 12, "history did not finish");
                }
                let done = w.frame(vec![]);
                assert_eq!(
                    w.app.controller.document().entities.len(),
                    expected_entities
                );
                assert_eq!(
                    ["Undo", "Redo"].map(|name| label(&done, name)),
                    history_positions
                );
                assert!(label(&done, "History updated.").x > canvas.right());
            }
            assert_eq!(w.app.controller.document().entities.len(), 2);
            let copy = *w
                .app
                .controller
                .document()
                .entities
                .keys()
                .find(|&&other| other != id)
                .unwrap();
            let original = w.app.controller.document().entities[&id].geometry.clone();
            let before = w.app.controller.document().entities[&copy].geometry.clone();
            let undo = w.app.controller.coordinator().undo_len();
            // Cancel the exact worker after pointer-up, before the next UI poll.
            w.stroke(p, p + egui::vec2(25., 10.));
            w.key(Key::Escape);
            assert_eq!(w.app.controller.coordinator().undo_len(), undo);
            assert_eq!(w.app.controller.document().entities[&copy].geometry, before);
            w.stroke(p, p + egui::vec2(25., 10.));
            let time = std::time::Instant::now();
            while w.app.controller.coordinator().undo_len() == undo {
                assert!(
                    time.elapsed().as_secs() < 10,
                    "Dyntopo stroke was not published"
                );
                w.frame(vec![]);
            }
            let after = &w.app.controller.document().entities[&copy].geometry;
            let (Geometry::Mesh(old), Geometry::Mesh(new)) = (&before, after) else {
                panic!()
            };
            assert_ne!(old.faces.len(), new.faces.len());
            assert_eq!(w.app.controller.document().entities[&id].geometry, original);
            let bytes = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            let saved = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
            assert_eq!(saved.entities[&copy].geometry, *after);
            assert_eq!(
                saved.entities[&copy].extension(sculpt_levels::DYNAMIC_SLOT),
                w.app.controller.document().entities[&copy].extension(sculpt_levels::DYNAMIC_SLOT)
            );
            w.app.controller.undo().unwrap();
            assert_eq!(w.app.controller.document().entities[&copy].geometry, before);
            w.app.controller.redo().unwrap();
            assert_eq!(
                w.app.controller.document().entities[&copy].geometry,
                saved.entities[&copy].geometry
            );
            w.app.controller.undo().unwrap();
            for mode in ["off", "X", "XYZ"] {
                for axis in match mode {
                    "X" => &["X"][..],
                    "XYZ" => &["Y", "Z"][..],
                    _ => &[],
                } {
                    click(&mut w, axis);
                }
                for brush in [
                    "Brush", "Crease", "Flatten", "Inflate", "Pinch", "Smooth", "Twist", "Drag",
                ] {
                    click(&mut w, brush);
                    let a = p + egui::vec2(23., 12.);
                    w.stroke(a, a + egui::vec2(30., 14.));
                    let started = std::time::Instant::now();
                    while w.app.controller.coordinator().undo_len() == undo {
                        assert!(
                            started.elapsed().as_secs() < 10,
                            "{brush} / {mode} did not commit"
                        );
                        w.frame(vec![]);
                    }
                    let Geometry::Mesh(result) =
                        &w.app.controller.document().entities[&copy].geometry
                    else {
                        panic!()
                    };
                    let Geometry::Mesh(baseline) = &before else {
                        panic!()
                    };
                    assert_ne!(result.faces.len(), baseline.faces.len(), "{brush} / {mode}");
                    assert!(
                        baseline
                            .vertices
                            .iter()
                            .zip(&result.vertices)
                            .any(|(a, b)| a != b),
                        "{brush} / {mode} did not move the surface"
                    );
                    assert_eq!(w.app.controller.coordinator().undo_len(), undo + 1);
                    w.app.controller.undo().unwrap();
                    assert_eq!(w.app.controller.document().entities[&copy].geometry, before);
                }
            }
            w.app.controller.undo().unwrap();
            assert_eq!(w.app.controller.document().entities.len(), 1);
            assert!(!w.app.controller.document().entities[&id].attributes.hidden);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn art_sculpt_opens_free_view_and_restores_matrix_after_orbit() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_art_sculpt)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn preview_cancel_and_apply_a_coarse_base_for_an_imported_mesh() {
    std::thread::Builder::new().stack_size(16<<20).spawn(||{
        use lamynus_core::{geometry::Geometry,model::Entity,sculpt_levels::{self,Levels}};
        let profile=(0..=24).map(|i|{let a=std::f64::consts::PI*i as f64/24.;(8.*a.sin(),-8.*a.cos())}).collect::<Vec<_>>();
        let fine=lamynus_core::settings::revolve_profile(&profile,64).unwrap();
        let e=Entity::new("Imported",Geometry::Mesh(fine.clone()),None);let id=e.id;
        let mut doc=Document::new("Imported");doc.entities.insert(id,e);
        let mut w=Window::with_document(doc);w.enter_sculpt();
        for commit in [false,true] {
            let button=label(&w.frame(vec![]),"Coarse base");w.click(button);
            let start=std::time::Instant::now();
            let ready=loop {
                let o=w.frame(vec![]);
                if o.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()=="Apply coarse level")){break o;}
                assert!(start.elapsed().as_secs()<20,"coarse preview did not become ready");
            };
            assert_eq!(w.app.controller.coordinator().undo_len(),0);
            w.click(label(&ready,if commit{"Apply coarse level"}else{"Cancel"}));
            assert_eq!(w.app.controller.coordinator().undo_len(),usize::from(commit));
            assert_eq!(w.app.controller.document().entities[&id].geometry,Geometry::Mesh(fine.clone()));
        }
        let e=&w.app.controller.document().entities[&id];
        let levels=Levels::decode(e.extension(sculpt_levels::SLOT),&Default::default()).unwrap();
        assert_eq!(levels.lower[0].imported.len(),fine.vertices.len());
        assert!(sculpt_levels::triangles(&levels.lower[0].mesh).unwrap().len()<sculpt_levels::triangles(&fine).unwrap().len());
    }).unwrap().join().unwrap();
}

#[test]
fn mirror_axes_follow_the_transformed_mesh_for_all_eight_brushes() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Transform},
                model::Entity,
            };
            use std::collections::BTreeMap;
            let original = lamynus_core::settings::sphere([0.; 3], 18., 48).unwrap();
            let key = |p: [f64; 3]| p.map(|v| (v * 1e7).round() as i64);
            let indices: BTreeMap<_, _> = original
                .vertices
                .iter()
                .enumerate()
                .map(|(i, &p)| (key(p), i))
                .collect();
            let placement = Transform([
                [0., -1., 0., 8.],
                [1.2, 0., 0., 7.],
                [0., 0., 0.8, 3.],
                [0., 0., 0., 1.],
            ]);
            let mut entity = Entity::new(
                "round mirror fixture",
                Geometry::Mesh(original.clone()),
                None,
            );
            entity.placement = placement;
            let id = entity.id;
            let mut doc = Document::new("Sculpt Mirror");
            doc.entities.insert(id, entity);
            let mut w = Window::with_document(doc);
            let camera = &mut w
                .app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            camera.target = placement.point([0.; 3]).unwrap();
            camera.eye = placement.point([0., -40., 0.]).unwrap();
            camera.up = [0., 0., 1.];
            camera.revision += 1;
            let canvas = w.enter_sculpt();
            let start = canvas.center() + egui::vec2(101., -80.);
            let end = start + egui::vec2(14., 33.);
            let mesh = |w: &Window| match &w.app.controller.document().entities[&id].geometry {
                Geometry::Mesh(m) => m.clone(),
                _ => panic!("mesh expected"),
            };
            let toggle = |w: &mut Window, axis: &str| {
                let p = label(&w.frame(vec![]), axis);
                w.click(p);
            };
            toggle(&mut w, "X");
            for (brush, mask) in [
                ("Brush", 1),
                ("Crease", 1),
                ("Flatten", 1),
                ("Inflate", 1),
                ("Pinch", 1),
                ("Smooth", 1),
                ("Twist", 1),
                ("Drag", 1),
                ("Brush", 3),
                ("Brush", 7),
                ("Crease", 7),
                ("Flatten", 7),
                ("Inflate", 7),
                ("Pinch", 7),
                ("Smooth", 7),
                ("Twist", 7),
                ("Drag", 7),
            ] {
                if mask == 3 {
                    toggle(&mut w, "Y");
                }
                if mask == 7 && brush == "Brush" {
                    toggle(&mut w, "Z");
                }
                let p = label(&w.frame(vec![]), brush);
                w.click(p);
                w.stroke(start, end);
                let edited = mesh(&w);
                assert_eq!(
                    w.app.controller.coordinator().undo_len(),
                    1,
                    "{brush} {mask}"
                );
                let mut all_octants = std::collections::BTreeSet::new();
                for (i, &p) in original.vertices.iter().enumerate() {
                    let delta: [f64; 3] = std::array::from_fn(|a| edited.vertices[i][a] - p[a]);
                    if delta.iter().all(|v| v.abs() < 1e-8) {
                        continue;
                    }
                    all_octants.insert(p.map(|v| v > 0.));
                    for axis in 0..3 {
                        if mask & (1 << axis) == 0 {
                            continue;
                        }
                        let mut opposite = p;
                        opposite[axis] *= -1.;
                        let j = indices[&key(opposite)];
                        for c in 0..3 {
                            let expected = delta[c] * if c == axis { -1. } else { 1. };
                            let actual = edited.vertices[j][c] - original.vertices[j][c];
                            assert!(
                                (actual - expected).abs() < 1e-7,
                                "{brush}: axis {axis}, {i}/{j}, {actual} vs {expected}"
                            );
                        }
                    }
                }
                assert_eq!(
                    all_octants.len(),
                    1usize << i32::count_ones(mask),
                    "{brush} {mask}"
                );
                w.app.controller.undo().unwrap();
                assert_eq!(mesh(&w), original);
                w.app.controller.redo().unwrap();
                assert_eq!(mesh(&w), edited);
                w.app.controller.undo().unwrap();
            }
            // Coincident stamps at the local X=0 seam get the same strength as a single dab.
            let draw = label(&w.frame(vec![]), "Brush");
            w.click(draw);
            toggle(&mut w, "Y");
            toggle(&mut w, "Z");
            w.click(canvas.center());
            let on = mesh(&w);
            w.app.controller.undo().unwrap();
            toggle(&mut w, "X");
            w.click(canvas.center());
            let off = mesh(&w);
            for (a, b) in on.vertices.iter().zip(&off.vertices) {
                for k in 0..3 {
                    assert!((a[k] - b[k]).abs() < 1e-8, "double strength at seam");
                }
            }
            w.app.controller.undo().unwrap();
            toggle(&mut w, "X");
            w.button(start, PointerButton::Primary, true);
            w.frame(vec![Event::PointerMoved(end)]);
            w.key(Key::Escape);
            w.button(end, PointerButton::Primary, false);
            assert_eq!(mesh(&w), original);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            // A later brush must preserve symmetry even if a folded quad was
            // hit on different display diagonals on the two sides.
            for brush in [
                "Brush", "Crease", "Flatten", "Inflate", "Pinch", "Smooth", "Twist", "Drag",
            ] {
                let p = label(&w.frame(vec![]), brush);
                w.click(p);
                w.stroke(start, end);
                let edited = mesh(&w);
                for (i, &[x, y, z]) in original.vertices.iter().enumerate() {
                    let j = indices[&key([-x, y, z])];
                    let [a, b, c] = edited.vertices[i];
                    for (lhs, rhs) in edited.vertices[j].into_iter().zip([-a, b, c]) {
                        assert!((lhs - rhs).abs() < 1e-7, "accumulated {brush}");
                    }
                }
            }
            assert_eq!(w.app.controller.coordinator().undo_len(), 8);
        })
        .unwrap()
        .join()
        .unwrap();
}

fn check_art_sculpt() {
    let mut w = Window::new();
    let previous = w.app.controller.workspace.clone();
    w.click(w.app.main_category_rect(5).unwrap().center());
    w.frame(vec![]);
    assert_eq!(w.app.main_menu_category(), 5);
    let nav = w.app.main_category_rect(5).unwrap();
    let palette_top = w.app.main_category_rect(6).unwrap().top();
    let palette_bottom = w.app.main_category_rect(11).unwrap().bottom();
    let sculpt_icon = w
        .app
        .rail_icon_rects
        .iter()
        .filter(|r| r.left() > nav.right() && r.top() >= palette_top && r.bottom() <= palette_bottom + 0.5)
        .nth(4)
        .expect("fifth Art icon")
        .center();
    w.click(sculpt_icon);
    let output = w.frame(vec![]);
    assert!(w.app.sidebar_rect.is_none() && w.app.rail_icon_rects.is_empty());
    assert_eq!(w.app.view_rects.len(), 1);
    let canvas = w.app.view_rects[&ViewId::Perspective];
    assert_eq!(
        w.app.controller.workspace.views[&ViewId::Perspective].mode,
        DisplayMode::Shaded
    );
    assert!(label(&output, "Brushes").x < canvas.left());
    assert!(label(&output, "Tool").x > canvas.right());
    assert!(label(&output, "ZAdd").y < canvas.top());
    let narrow = w.frame_at(vec![], egui::vec2(800., 600.));
    let small_canvas = w.app.view_rects[&ViewId::Perspective];
    for name in [
        "ZAdd",
        "ZSub",
        "Draw Size",
        "Z Intensity",
        "Mirror",
        "X",
        "Y",
        "Z",
        "Exit Sculpt",
    ] {
        let p = label(&narrow, name);
        assert!(
            p.x > 0. && p.x < 800. && p.y < small_canvas.top(),
            "{name} at {p:?}"
        );
    }
    assert!(label(&narrow, "X").x < label(&narrow, "Z").x);
    let output = w.frame(vec![]);
    let smooth = label(&output, "Smooth");
    w.click(smooth);
    assert!(label(&w.frame(vec![]), "Sculpt Smooth").x > canvas.right());
    let start = canvas.center();
    let end = start + egui::vec2(70., 15.);
    w.frame(vec![Event::PointerMoved(start)]);
    w.button(start, PointerButton::Secondary, true);
    w.frame(vec![Event::PointerMoved(end)]);
    w.button(end, PointerButton::Secondary, false);
    let output = w.frame(vec![]);
    assert_ne!(
        w.app.controller.workspace.views[&ViewId::Perspective]
            .camera
            .eye,
        previous.views[&ViewId::Perspective].camera.eye
    );
    w.click(label(&output, "Exit Sculpt"));
    w.frame(vec![]);
    assert_eq!(w.app.controller.workspace, previous);
    assert!(w.app.sidebar_rect.is_some());
    assert_eq!(w.app.view_rects.len(), 4);
}

#[test]
fn mirror_reaches_the_surface_when_the_other_side_has_no_matching_vertices() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{geometry::Geometry, model::Entity};
            let mut original = lamynus_core::settings::sphere([0.; 3], 18., 48).unwrap();
            for p in &mut original.vertices {
                if p[0] < -1e-6 {
                    p[1] += 0.12;
                }
            }
            let mut doc = Document::new("asymmetric sculpt mesh");
            let entity = Entity::new("offset left side", Geometry::Mesh(original.clone()), None);
            let id = entity.id;
            doc.entities.insert(id, entity);
            let mut w = Window::with_document(doc);
            let camera = &mut w
                .app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            camera.eye = [0., -40., 0.];
            camera.target = [0.; 3];
            camera.up = [0., 0., 1.];
            camera.revision += 1;
            let center = w.enter_sculpt().center();
            let x = label(&w.frame(vec![]), "X");
            w.click(x);
            w.stroke(
                center + egui::vec2(100., -44.),
                center + egui::vec2(104., -13.),
            );
            let Geometry::Mesh(m) = &w.app.controller.document().entities[&id].geometry else {
                panic!()
            };
            let mut counts = [0; 2];
            for (a, b) in original.vertices.iter().zip(&m.vertices) {
                if a != b {
                    counts[usize::from(a[0] > 0.)] += 1;
                    assert!(a[1] < 0., "front-facing stroke reached back");
                }
            }
            assert!(counts.into_iter().all(|n| n > 0));
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn cmd_and_escape_round_trip_from_a_maximized_side_view() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_cmd_sculpt)
        .unwrap()
        .join()
        .unwrap();
}

fn check_cmd_sculpt() {
    let mut w = Window::new();
    w.app
        .controller
        .workspace
        .toggle_maximize(ViewId::SideView)
        .unwrap();
    let previous = w.app.controller.workspace.clone();
    w.app.focus_command_editor();
    w.frame(vec![]);
    w.frame(vec![Event::Text("Sculpt".into())]);
    w.key(Key::Enter);
    w.frame(vec![]);
    assert_eq!(
        w.app.controller.workspace.visible_views(),
        [ViewId::Perspective]
    );
    assert!(w.app.sidebar_rect.is_none());
    w.key(Key::Escape);
    w.frame(vec![]);
    assert_eq!(w.app.controller.workspace, previous);
    assert_eq!(
        w.app.view_rects.keys().copied().collect::<Vec<_>>(),
        [ViewId::SideView]
    );
    assert!(w.app.sidebar_rect.is_some());
}

#[test]
fn enabled_brushes_edit_front_surface_with_one_undo_per_stroke() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh, Transform},
                model::Entity,
            };
            let mut vertices = vec![];
            let mut faces = vec![];
            let n = 31usize;
            for sheet in 0..2 {
                for j in 0..n {
                    for i in 0..n {
                        let x = (i as f64 - 15.) * 0.5;
                        let y = (j as f64 - 15.) * 0.5;
                        vertices.push([
                            x,
                            y,
                            0.22 * (x * 1.8).cos() * (y * 1.4).cos() - sheet as f64 * 0.55,
                        ]);
                        if i + 1 < n && j + 1 < n {
                            let a = (sheet * n * n + j * n + i) as u32;
                            faces.push(vec![a, a + 1, a + n as u32 + 1, a + n as u32]);
                        }
                    }
                }
            }
            let original = Mesh {
                colors: vec![[125, 180, 210, 255]; vertices.len()],
                normals: vec![[1., 0., 0.]; vertices.len()],
                vertices,
                faces,
                corner_uvs: vec![],
            };
            let mut entity = Entity::new("two close skins", Geometry::Mesh(original.clone()), None);
            entity.placement = Transform::translation([1., 0., 0.]);
            let id = entity.id;
            let mut doc = Document::new("sculpt test");
            doc.entities.insert(id, entity);
            let mut w = Window::with_document(doc);
            let canvas = w.enter_sculpt();
            let start = canvas.center();
            let end = start + egui::vec2(38., 11.);
            let mesh = |w: &Window| match &w.app.controller.document().entities[&id].geometry {
                Geometry::Mesh(m) => m.clone(),
                _ => panic!(),
            };
            let mut results = vec![];
            for (name, _) in lamynus_app::sculpt_catalog::enabled()
                .filter(|(_, b)| !b.paints_mask() && *b != lamynus_scene::sculpt::Brush::FaceSetPaint)
            {
                let brush = name.strip_prefix("Sculpt ").unwrap();
                if [
                    "Brush", "Crease", "Flatten", "Inflate", "Pinch", "Smooth", "Twist", "Drag",
                ]
                .contains(&brush)
                {
                    let pos = label(&w.frame(vec![]), brush);
                    w.click(pos);
                } else {
                    w.app.focus_command_editor();
                    w.frame(vec![]);
                    w.frame(vec![Event::Text(name.replace(' ', ""))]);
                    w.key(Key::Enter);
                    assert!(label(&w.frame(vec![]), name).x > canvas.right());
                }
                w.stroke(start, end);
                let edited = mesh(&w);
                assert_eq!(w.app.controller.coordinator().undo_len(), 1, "{brush}");
                let moved = original.vertices[..n * n]
                    .iter()
                    .zip(&edited.vertices)
                    .filter(|(a, b)| a != b)
                    .count();
                assert!((1..n * n / 2).contains(&moved), "{brush}: {moved}");
                assert_eq!(
                    &edited.vertices[n * n..],
                    &original.vertices[n * n..],
                    "{brush} reached back skin"
                );
                assert_eq!(edited.faces, original.faces);
                assert_eq!(edited.colors, original.colors);
                assert_eq!(&edited.normals[n * n..], &original.normals[n * n..]);
                assert!(edited.normals[..n * n].iter().any(|normal| normal[2] > 0.5));
                assert!(
                    !results.contains(&edited.vertices),
                    "{brush} duplicated another brush"
                );
                results.push(edited.vertices.clone());
                w.app.controller.undo().unwrap();
                assert_eq!(mesh(&w), original);
                w.app.controller.redo().unwrap();
                assert_eq!(mesh(&w), edited);
                let limits = lamynus_core::budget::Limits::default();
                let bytes =
                    lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
                let reopened = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
                assert_eq!(reopened.entities[&id].geometry, Geometry::Mesh(edited));
                w.app.controller.undo().unwrap();
            }
            let pick = label(&w.frame(vec![]), "Pick another mesh");
            w.click(pick);
            w.click(start);
            assert_eq!(mesh(&w), original);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            assert!(label(&w.frame(vec![]), "Pick another mesh").x > canvas.right());
            let draw = label(&w.frame(vec![]), "Brush");
            w.click(draw);
            let zsub = label(&w.frame(vec![]), "ZSub");
            w.click(zsub);
            w.stroke(start, end);
            assert!(
                mesh(&w)
                    .vertices
                    .iter()
                    .zip(&original.vertices)
                    .any(|(a, b)| a[2] < b[2] - 0.001)
            );
            w.app.controller.undo().unwrap();
            w.button(start, PointerButton::Primary, true);
            w.frame(vec![Event::PointerMoved(end)]);
            w.key(Key::Escape);
            w.button(end, PointerButton::Primary, false);
            assert_eq!(mesh(&w), original);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            assert_eq!(w.app.view_rects.len(), 1);
            w.click(canvas.min + egui::vec2(4., 4.));
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[cfg(feature = "occt-brep")]
#[test]
fn cad_sphere_offers_a_separate_sculpt_mesh_and_restores_original_on_undo() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::geometry::Geometry;
            let mut w = Window::with_document(Document::with_template_tolerance("sculpt sphere"));
            let controller = &mut w.app.controller;
            controller.submit("Sphere").unwrap();
            controller.accept_world_point([0., 0., 0.]).unwrap();
            controller.submit("6").unwrap();
            let id = *controller.document().entities.keys().next().unwrap();
            let original = controller.document().entities[&id].clone();
            let baseline = controller.coordinator().undo_len();
            let canvas = w.enter_sculpt();
            w.click(canvas.center());
            let copy = label(&w.frame(vec![]), "Create mesh copy");
            assert_eq!(w.app.controller.coordinator().undo_len(), baseline);
            w.click(copy);
            let doc = w.app.controller.document();
            assert!(doc.entities[&id].attributes.hidden);
            assert_eq!(doc.entities[&id].geometry, original.geometry);
            let mesh_id = *doc.entities.keys().find(|&&key| key != id).unwrap();
            let before = doc.entities[&mesh_id].geometry.clone();
            assert!(matches!(before, Geometry::Mesh(_)));
            w.stroke(canvas.center(), canvas.center() + egui::vec2(42., 0.));
            assert_ne!(
                w.app.controller.document().entities[&mesh_id].geometry,
                before
            );
            assert_eq!(w.app.controller.coordinator().undo_len(), baseline + 2);
            let undo = label(&w.frame(vec![]), "Undo");
            w.click(undo);
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while w.app.controller.coordinator().undo_len() == baseline + 2 {
                w.frame(vec![]);
                assert!(std::time::Instant::now() < deadline, "Undo button");
            }
            assert_eq!(w.app.view_rects.len(), 1, "Undo stays in Sculpt");
            assert_eq!(
                w.app.controller.document().entities[&mesh_id].geometry,
                before
            );
            w.app.controller.undo().unwrap();
            assert_eq!(w.app.controller.document().entities.len(), 1);
            assert_eq!(
                w.app.controller.document().entities[&id].geometry,
                original.geometry
            );
            assert!(!w.app.controller.document().entities[&id].attributes.hidden);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn open_surface_mesh_and_checked_grid_nurbs_keep_sources_and_undo() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_grid_round_trip)
        .unwrap()
        .join()
        .unwrap();
}

fn check_grid_round_trip() {
    use lamynus_core::{
        geometry::{Geometry, NurbsSurface},
        model::Entity,
    };
    let mut doc = Document::new("Grid conversion");
    let knots = vec![0., 0., 1., 1.];
    let source = Entity::new(
        "Sheet",
        Geometry::Surface(NurbsSurface {
            degree: [1, 1],
            size: [2, 2],
            poles: vec![[-5., -5., 0.], [-5., 5., 0.], [5., -5., 0.], [5., 5., 0.]],
            weights: vec![1.; 4],
            knots: [knots.clone(), knots],
            domain: [[0., 1.]; 2],
            periodic: [false; 2],
            reversed: false,
        }),
        None,
    );
    doc.entities.insert(source.id, source.clone());
    let mut w = Window::with_document(doc);
    let click = |w: &mut Window, name: &str| {
        for _ in 0..12 {
            w.frame(vec![]);
        }
        let pos = label(&w.frame(vec![]), name);
        w.click(pos);
    };
    let canvas = w.enter_sculpt();
    w.click(canvas.center());
    click(&mut w, "Create mesh copy");
    let mesh_id = *w
        .app
        .controller
        .document()
        .entities
        .keys()
        .find(|&&id| id != source.id)
        .unwrap();
    let mesh = w.app.controller.document().entities[&mesh_id]
        .geometry
        .clone();
    assert!(matches!(&mesh,Geometry::Mesh(m) if m.faces.len()==1024 && m.faces[0].len()==4));
    click(&mut w, "Grid to NURBS");
    click(&mut w, "Check grid");
    assert_eq!(w.app.controller.coordinator().undo_len(), 1);
    click(&mut w, "Cancel check");
    click(&mut w, "Check grid");
    w.click(canvas.center());
    let sculpted = w.app.controller.document().entities[&mesh_id]
        .geometry
        .clone();
    assert_ne!(sculpted, mesh);
    // The previous check must expire when a stroke changes the source stamp.
    click(&mut w, "Check grid");
    click(&mut w, "0.05");
    click(&mut w, "Create NURBS copy");
    let doc = w.app.controller.document();
    assert_eq!(doc.entities.len(), 3);
    assert!(doc.entities[&mesh_id].attributes.hidden);
    assert_eq!(doc.entities[&mesh_id].geometry, sculpted);
    assert_eq!(doc.entities[&source.id].geometry, source.geometry);
    let created = doc
        .entities
        .values()
        .find(|e| !e.attributes.hidden)
        .unwrap();
    let Geometry::Mesh(m) = &sculpted else {
        panic!()
    };
    assert!(
        matches!(&created.geometry,Geometry::Surface(s) if s.size==[33,33] && s.poles==m.vertices)
    );
    let limits = lamynus_core::budget::Limits::default();
    let saved = lamynus_archive::Archive::encode(doc, &limits).unwrap();
    assert_eq!(
        lamynus_archive::Archive::decode(&saved, &limits)
            .unwrap()
            .entities[&created.id]
            .geometry,
        created.geometry
    );
    w.app.controller.undo().unwrap();
    assert!(
        !w.app.controller.document().entities[&mesh_id]
            .attributes
            .hidden
    );
    w.app.controller.undo().unwrap();
    assert_eq!(
        w.app.controller.document().entities[&mesh_id].geometry,
        mesh
    );
    w.app.controller.undo().unwrap();
    assert_eq!(w.app.controller.document().entities.len(), 1);
    assert!(
        !w.app.controller.document().entities[&source.id]
            .attributes
            .hidden
    );
}

#[test]
fn grid_above_tolerance_requires_explicit_change() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh},
                model::Entity,
            };
            let mut doc = Document::new("Saddle");
            let e = Entity::new(
                "Saddle",
                Geometry::Mesh(Mesh {
                    vertices: vec![[0., 0., 0.], [3., 0., 0.], [3., 3., 0.08], [0., 3., 0.]],
                    faces: vec![vec![0, 1, 2, 3]],
                    colors: vec![],
                    normals: vec![],
                    corner_uvs: vec![],
                }),
                None,
            );
            doc.entities.insert(e.id, e);
            let mut w = Window::with_document(doc);
            w.enter_sculpt();
            let click = |w: &mut Window, name: &str| {
                for _ in 0..12 {
                    w.frame(vec![]);
                }
                let pos = label(&w.frame(vec![]), name);
                w.click(pos);
            };
            click(&mut w, "Grid to NURBS");
            click(&mut w, "Check grid");
            label(&w.frame(vec![]), "Exceeds tolerance");
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            click(&mut w, "0.05");
            click(&mut w, "Create NURBS copy");
            assert_eq!(w.app.controller.document().entities.len(), 2);
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn locked_group_free_sync_radial_and_atomic_history() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh, Transform},
                model::Entity,
            };
            let mut doc = Document::new("Sculpt group");
            let mut ids = vec![];
            for (x, scale) in [(-6., 1.), (6., 2.), (0., 1.)] {
                let mut vertices = vec![];
                let mut faces = vec![];
                for y in 0..=32u32 {
                    for x in 0..=32u32 {
                        vertices.push([
                            (x as f64 - 16.) * scale * 0.2,
                            (y as f64 - 16.) * scale * 0.2,
                            0.,
                        ]);
                        if x < 32 && y < 32 {
                            let i = y * 33 + x;
                            faces.push(vec![i, i + 1, i + 34, i + 33]);
                        }
                    }
                }
                let mesh = Mesh {
                    vertices,
                    faces,
                    normals: vec![],
                    colors: vec![],
                    corner_uvs: vec![],
                };
                let mut e = Entity::new("Petal", Geometry::Mesh(mesh), None);
                e.placement = Transform::translation([x, if x == 0. { 10. } else { 0. }, 0.]);
                ids.push(e.id);
                doc.entities.insert(e.id, e);
            }
            let marker = Entity::new("Marker", Geometry::Point([0., 4., 0.]), None);
            ids.push(marker.id);
            doc.entities.insert(marker.id, marker);
            let original = doc.clone();
            let mut w = Window::with_document(doc);
            w.app.select_objects(&[ids[0], ids[1], ids[3]]).unwrap();
            let camera = &mut w
                .app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            camera.target = [-6., 0., 0.];
            camera.eye = [-6., 0., 36.];
            camera.up = [0., 1., 0.];
            camera.revision += 1;
            let canvas = w.enter_sculpt();
            let start = canvas.center();
            let end = start + egui::vec2(25., 4.);
            let choose = |w: &mut Window, name: &str| {
                let p = label(&w.frame(vec![]), name);
                w.click(p);
            };
            choose(&mut w, "Group (2)");
            for mode in ["Free", "Sync", "Same mm", "Radial"] {
                choose(&mut w, mode);
                w.button(start, PointerButton::Primary, true);
                w.frame(vec![Event::PointerMoved(end)]);
                w.key(Key::Escape);
                w.button(end, PointerButton::Primary, false);
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                w.stroke(start, end);
                let edited = w.app.controller.document().clone();
                assert_eq!(w.app.controller.coordinator().undo_len(), 1, "{mode}");
                for (i, id) in ids.iter().enumerate() {
                    assert_eq!(
                        edited.entities[id].placement,
                        original.entities[id].placement
                    );
                    assert_eq!(
                        edited.entities[id].geometry != original.entities[id].geometry,
                        i == 0 || (i == 1 && mode != "Free"),
                        "{mode} member {i}"
                    );
                }
                let height = |i: usize| {
                    let Geometry::Mesh(m) = &edited.entities[&ids[i]].geometry else {
                        panic!()
                    };
                    m.vertices[16 * 33 + 16][2]
                };
                if mode != "Free" {
                    let ratio = if mode == "Sync" { 2. } else { 1. };
                    assert!(height(0) > 0.);
                    // Repeated dabs hit different interpolated normals on a 0.2 vs
                    // 0.4 mm grid. Compare heights within 1 micron. The separate
                    // camera test checks exact mm path length independent of mesh sampling.
                    let tolerance = if mode == "Sync" { 1e-6 } else { 0.001 };
                    assert!(
                        (height(1) - height(0) * ratio).abs() < tolerance,
                        "{mode} {} {}",
                        height(0),
                        height(1)
                    );
                }
                let limits = lamynus_core::budget::Limits::default();
                let saved = lamynus_archive::Archive::encode(&edited, &limits).unwrap();
                let reopened = lamynus_archive::Archive::decode(&saved, &limits).unwrap();
                w.app.controller.undo().unwrap();
                for id in &ids {
                    assert_eq!(
                        w.app.controller.document().entities[id].geometry,
                        original.entities[id].geometry
                    );
                    assert_eq!(reopened.entities[id].geometry, edited.entities[id].geometry);
                }
                w.app.controller.redo().unwrap();
                for id in &ids {
                    assert_eq!(
                        w.app.controller.document().entities[id].geometry,
                        edited.entities[id].geometry
                    );
                }
                w.app.controller.undo().unwrap();
                w.frame(vec![]);
            }
            choose(&mut w, "Sync");
            choose(&mut w, "Paint face sets");
            w.stroke(start, end);
            let sets = lamynus_core::sculpt_face_sets::SLOT;
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            for (i, id) in ids.iter().enumerate() {
                let e = &w.app.controller.document().entities[id];
                assert_eq!(e.extension(sets).is_some(), i < 2);
                assert_eq!(e.geometry, original.entities[id].geometry);
            }
            choose(&mut w, "Isolate");
            w.click(start);
            assert_eq!(w.app.controller.coordinator().undo_len(), 2);
            for id in &ids[..2] {
                let e = &w.app.controller.document().entities[id];
                let Geometry::Mesh(mesh) = &e.geometry else {
                    panic!()
                };
                let state =
                    lamynus_core::sculpt_face_sets::decode_visibility(mesh, e.extension(sets).unwrap())
                        .unwrap();
                assert!(state.hidden.contains(&0));
            }
            w.app.controller.undo().unwrap();
            w.app.controller.undo().unwrap();
            assert!(ids.iter().all(|id| {
                w.app.controller.document().entities[id]
                    .extension(sets)
                    .is_none()
            }));
            w.frame(vec![]);
            choose(&mut w, "Paint mask");
            w.stroke(start, end);
            let masked = |w: &Window, i: usize| {
                w.app.controller.document().entities[&ids[i]]
                    .extension(lamynus_core::sculpt_mask::SLOT)
                    .is_some()
            };
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            for i in 0..ids.len() {
                assert_eq!(masked(&w, i), i < 2);
                assert_eq!(
                    w.app.controller.document().entities[&ids[i]].geometry,
                    original.entities[&ids[i]].geometry
                );
            }
            choose(&mut w, "Clear mask");
            assert!(!masked(&w, 0) && !masked(&w, 1));
            w.app.controller.undo().unwrap();
            assert!(masked(&w, 0) && masked(&w, 1));
            w.app.controller.undo().unwrap();
            assert!(!masked(&w, 0) && !masked(&w, 1));
            choose(&mut w, "Brush");
            choose(&mut w, "Single");
            choose(&mut w, "Pick another mesh");
            w.key(Key::Escape);
            assert!(label(&w.frame(vec![]), "Pick another mesh").x > canvas.right());
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn mask_paint_protect_erase_filters_and_archive() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(check_mask)
        .unwrap()
        .join()
        .unwrap();
}

fn check_mask() {
    use lamynus_core::{
        geometry::{Geometry, Mesh},
        model::Entity,
        sculpt_mask::{self, SLOT},
    };
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        colors: vec![],
        normals: vec![],
        corner_uvs: vec![],
    };
    let n = 65u32;
    for j in 0..n {
        for i in 0..n {
            mesh.vertices
                .push([(i as f64 - 32.) * 0.12, (j as f64 - 32.) * 0.12, 0.]);
            mesh.colors.push([52, 137, 200, 255]);
            if i + 1 < n && j + 1 < n {
                let a = j * n + i;
                mesh.faces.push(vec![a, a + 1, a + n + 1, a + n]);
            }
        }
    }
    let mid = (32 * n + 32) as usize;
    let mut doc = Document::new("Mask");
    let e = Entity::new("Sheet", Geometry::Mesh(mesh.clone()), None);
    let id = e.id;
    doc.entities.insert(id, e);
    let setup = |doc| {
        let mut w = Window::with_document(doc);
        let camera = &mut w
            .app
            .controller
            .workspace
            .views
            .get_mut(&ViewId::Perspective)
            .unwrap()
            .camera;
        camera.target = [0.; 3];
        camera.eye = [0., 0., 36.];
        camera.up = [0., 1., 0.];
        camera.revision += 1;
        let point = w.enter_sculpt().center();
        (w, point)
    };
    let click = |w: &mut Window, name: &str| {
        w.frame(vec![]);
        let p = label(&w.frame(vec![]), name);
        w.click(p);
    };
    let weights = |w: &Window| {
        let e = &w.app.controller.document().entities[&id];
        e.extension(SLOT)
            .map(|ext| sculpt_mask::decode(&mesh, ext).unwrap())
            .unwrap_or_else(|| vec![0; mesh.vertices.len()])
    };
    let (mut w, p) = setup(doc);
    // Measure unmasked displacement on identical geometry.
    w.click(p);
    let height = |w: &Window| {
        let Geometry::Mesh(m) = &w.app.controller.document().entities[&id].geometry else {
            panic!()
        };
        m.vertices[mid][2]
    };
    let baseline = height(&w);
    assert!(baseline > 0.);
    w.app.controller.undo().unwrap();
    click(&mut w, "Paint mask");
    w.button(p, PointerButton::Primary, true);
    w.frame(vec![Event::PointerMoved(p + egui::vec2(8., 0.))]);
    w.key(Key::Escape);
    w.button(p, PointerButton::Primary, false);
    assert_eq!(weights(&w)[mid], 0);
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    click(&mut w, "Box");
    w.stroke(p - egui::vec2(15., 15.), p + egui::vec2(15., 15.));
    let region = weights(&w);
    assert_eq!(region[mid], 255);
    assert_eq!(region[0], 0);
    assert!(region.iter().all(|v| *v == 0 || *v == 255));
    w.app.controller.undo().unwrap();
    click(&mut w, "Polyline");
    let corners =
        [(-15., -15.), (15., -15.), (15., 15.), (-15., 15.)].map(|(x, y)| p + egui::vec2(x, y));
    w.click(corners[0]);
    w.click(corners[1]);
    w.key(Key::Enter);
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    w.click(corners[2]);
    w.key(Key::Escape);
    assert_eq!(weights(&w)[mid], 0);
    for by_key in [true, false] {
        for corner in corners {
            w.click(corner);
        }
        w.click(p);
        w.key(Key::Backspace);
        assert_eq!(w.app.controller.coordinator().undo_len(), 0);
        if by_key {
            w.key(Key::Enter);
        } else {
            w.click(corners[0]);
        }
        assert_eq!(weights(&w), region);
        assert_eq!(w.app.controller.coordinator().undo_len(), 1);
        w.app.controller.undo().unwrap();
    }
    click(&mut w, "Freehand");
    w.click(p);
    let first = weights(&w);
    assert!((127..=128).contains(&first[mid]));
    assert_eq!(first[0], 0);
    assert_eq!(
        w.app.controller.document().entities[&id].geometry,
        Geometry::Mesh(mesh.clone())
    );
    click(&mut w, "Back to Brush");
    w.click(p);
    let ratio = height(&w) / baseline;
    assert!((ratio - f64::from(255 - first[mid]) / 255.).abs() < 1e-8);
    w.app.controller.undo().unwrap();
    click(&mut w, "Paint mask");
    click(&mut w, "Erase");
    w.click(p);
    assert!(weights(&w)[mid] <= 1);
    w.app.controller.undo().unwrap();
    assert_eq!(weights(&w), first);
    click(&mut w, "Paint");
    w.click(p);
    w.click(p);
    let protected = weights(&w);
    assert_eq!(protected[mid], 255);
    click(&mut w, "Smooth with brush");
    w.click(p);
    let smooth = weights(&w);
    assert_ne!(smooth, protected);
    w.app.controller.undo().unwrap();
    assert_eq!(weights(&w), protected);
    let limits = lamynus_core::budget::Limits::default();
    let data = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
    let doc = lamynus_archive::Archive::decode(&data, &limits).unwrap();
    let (mut w, p) = setup(doc);
    assert_eq!(weights(&w), protected);
    click(&mut w, "Show mask");
    w.click(p);
    assert_eq!(height(&w), 0.);
    let Geometry::Mesh(after) = &w.app.controller.document().entities[&id].geometry else {
        panic!()
    };
    assert_ne!(after.vertices, mesh.vertices);
    assert_eq!(after.colors, mesh.colors);
    assert_eq!(weights(&w), protected);
    w.app.controller.undo().unwrap();
    click(&mut w, "Invert mask");
    let inverse = weights(&w);
    assert!(inverse.iter().zip(&protected).all(|(a, b)| *a == 255 - *b));
    click(&mut w, "Invert mask");
    assert_eq!(weights(&w), protected);
    click(&mut w, "Fill mask");
    assert!(weights(&w).iter().all(|v| *v == 255));
    let count = w.app.controller.coordinator().undo_len();
    w.click(p);
    assert_eq!(w.app.controller.coordinator().undo_len(), count);
    assert_eq!(
        w.app.controller.document().entities[&id].geometry,
        Geometry::Mesh(mesh.clone())
    );
    click(&mut w, "Clear mask");
    assert!(
        w.app.controller.document().entities[&id]
            .extension(SLOT)
            .is_none()
    );
    w.app.controller.undo().unwrap();
    assert_eq!(weights(&w)[0], 255);
    w.app.controller.redo().unwrap();
    assert_eq!(weights(&w)[mid], 0);
    w.frame(vec![]);
    w.click(p);
    assert_eq!(height(&w), baseline);
}

#[test]
fn face_sets_cancel_extend_boundary_archive_and_undo() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh},
                model::Entity,
                sculpt_face_sets as sets, sculpt_mask,
            };
            let mut mesh = Mesh {
                vertices: vec![],
                faces: vec![],
                colors: vec![],
                normals: vec![],
                corner_uvs: vec![],
            };
            for y in 0..33 {
                for x in 0..33 {
                    mesh.vertices
                        .push([(x as f64 - 16.) * 0.25, (y as f64 - 16.) * 0.25, 0.]);
                    mesh.colors.push([52, 137, 200, 255]);
                    let a = y * 33 + x;
                    if x < 32 && y < 32 {
                        mesh.faces.push(vec![a, a + 1, a + 34, a + 33]);
                    }
                }
            }
            let mut doc = Document::new("Face Sets");
            let e = Entity::new("Sheet", Geometry::Mesh(mesh.clone()), None);
            let id = e.id;
            doc.entities.insert(id, e);
            let mut w = Window::with_document(doc);
            let camera = &mut w
                .app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            camera.target = [0.; 3];
            camera.eye = [0., 0., 36.];
            camera.up = [0., 1., 0.];
            camera.revision += 1;
            w.app.focus_command_editor();
            w.frame(vec![]);
            w.frame(vec![Event::Text("SculptFaceSetPaint".into())]);
            w.key(Key::Enter);
            w.frame(vec![]);
            let p = w.app.view_rects[&ViewId::Perspective].center();
            let click = |w: &mut Window, text: &str| {
                w.frame(vec![]);
                let pos = label(&w.frame(vec![]), text);
                w.click(pos);
            };
            let labels = |d: &Document| {
                d.entities[&id]
                    .extension(sets::SLOT)
                    .map(|ext| sets::decode(&mesh, ext).unwrap())
                    .unwrap_or_else(|| vec![0; mesh.faces.len()])
            };
            w.button(p, PointerButton::Primary, true);
            w.key(Key::Escape);
            w.button(p, PointerButton::Primary, false);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            assert!(labels(w.app.controller.document()).iter().all(|&i| i == 0));
            w.click(p);
            let first = labels(w.app.controller.document());
            assert!(first.contains(&1) && first.contains(&0));
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            click(&mut w, "Extend");
            let dest = p + egui::vec2(51., 0.);
            w.stroke(p, dest);
            let second = labels(w.app.controller.document());
            assert!(second.iter().all(|&i| i <= 1));
            assert!(second.iter().sum::<u32>() > first.iter().sum());
            w.app.controller.undo().unwrap();
            assert_eq!(labels(w.app.controller.document()), first);
            w.app.controller.redo().unwrap();
            assert_eq!(labels(w.app.controller.document()), second);
            click(&mut w, "New");
            click(&mut w, "Box");
            w.stroke(p - egui::vec2(22., 22.), p + egui::vec2(22., 22.));
            let third = labels(w.app.controller.document());
            assert!(third.contains(&1) && third.contains(&2));
            click(&mut w, "Show face sets");
            assert_eq!(labels(w.app.controller.document()), third);
            click(&mut w, "Mask borders");
            let doc = w.app.controller.document();
            let weights = sculpt_mask::decode(
                &mesh,
                doc.entities[&id].extension(sculpt_mask::SLOT).unwrap(),
            )
            .unwrap();
            assert!(weights.contains(&255));
            assert_eq!(weights, sets::boundary_mask(&mesh, &third).unwrap());
            let limits = lamynus_core::budget::Limits::default();
            let restored = lamynus_archive::Archive::decode(
                &lamynus_archive::Archive::encode(doc, &limits).unwrap(),
                &limits,
            )
            .unwrap();
            assert_eq!(labels(&restored), third);
            assert_eq!(
                restored.entities[&id].geometry,
                Geometry::Mesh(mesh.clone())
            );
            click(&mut w, "Clear sets");
            assert!(
                w.app.controller.document().entities[&id]
                    .extension(sets::SLOT)
                    .is_none()
            );
            w.app.controller.undo().unwrap();
            assert_eq!(labels(w.app.controller.document()), third);
            assert_eq!(
                w.app.controller.document().entities[&id].geometry,
                Geometry::Mesh(mesh.clone())
            );
            click(&mut w, "Back to brush");
            w.click(p);
            let doc = w.app.controller.document();
            assert_eq!(labels(doc), third);
            let Geometry::Mesh(sculpted) = &doc.entities[&id].geometry else {
                panic!()
            };
            assert_ne!(sculpted.vertices, mesh.vertices);
            assert_eq!(sculpted.faces, mesh.faces);
            assert_eq!(sculpted.colors, mesh.colors);
            for (i, &weight) in weights.iter().enumerate() {
                if weight == 255 {
                    assert_eq!(sculpted.vertices[i], mesh.vertices[i]);
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn face_visibility_picks_through_hidden_skin_and_preserves_cad() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh},
                model::Entity,
                sculpt_face_sets as sets,
            };
            use lamynus_scene::{
                camera::Viewport,
                scene::{PickIntent, PickKind, Subelement},
            };
            let mut mesh = Mesh {
                vertices: vec![],
                faces: vec![],
                normals: vec![],
                colors: vec![],
                corner_uvs: vec![],
            };
            for z in [1., 0.] {
                let base = mesh.vertices.len() as u32;
                mesh.vertices
                    .extend([[-3., -3., z], [3., -3., z], [3., 3., z], [-3., 3., z]]);
                mesh.faces.push(vec![base, base + 1, base + 2, base + 3]);
            }
            let mut doc = Document::new("Visibility");
            let mut e = Entity::new("Two sheets", Geometry::Mesh(mesh.clone()), None);
            let id = e.id;
            e.extensions
                .insert(sets::SLOT.into(), sets::encode(&mesh, &[1, 2]).unwrap());
            doc.entities.insert(id, e);
            let mut w = Window::with_document(doc);
            let cam = &mut w
                .app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            cam.eye = [0., 0., 32.];
            cam.target = [0.; 3];
            cam.up = [0., 1., 0.];
            cam.revision += 1;
            let rect = w.enter_sculpt();
            let p = rect.center() + egui::vec2(3., 5.);
            let vp = Viewport {
                origin: [rect.left() as f64, rect.top() as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let camera = w.app.controller.workspace.views[&ViewId::Perspective]
                .camera
                .clone();
            let hit = |w: &Window, sculpt: bool| {
                let scene = w.app.controller.scene().unwrap();
                let screen = [p.x as f64, p.y as f64];
                if sculpt {
                    scene.pick_sculpt_face(screen, &camera, vp).unwrap()
                } else {
                    scene
                        .pick_kind(
                            screen,
                            &camera,
                            vp,
                            1.,
                            PickIntent::Reference { snap_locked: true },
                            PickKind::Face,
                        )
                        .unwrap()
                }
                .map(|h| match h.subset {
                    Subelement::MeshFace(i) => i,
                    _ => panic!(),
                })
            };
            let hidden = |doc: &Document| {
                let e = &doc.entities[&id];
                assert_eq!(e.geometry, Geometry::Mesh(mesh.clone()));
                let state =
                    sets::decode_visibility(&mesh, e.extension(sets::SLOT).unwrap()).unwrap();
                assert_eq!(state.ids, [1, 2]);
                state.hidden.into_iter().collect::<Vec<_>>()
            };
            let click = |w: &mut Window, name: &str| {
                w.frame(vec![]);
                let point = label(&w.frame(vec![]), name);
                w.click(point);
            };
            assert_eq!(hit(&w, true), Some(0));
            click(&mut w, "Hide picked");
            w.key(Key::Escape);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            click(&mut w, "Hide picked");
            w.click(p);
            assert_eq!(hidden(w.app.controller.document()), [1]);
            assert_eq!(hit(&w, true), Some(1));
            assert_eq!(hit(&w, false), Some(0));
            click(&mut w, "Show face sets");
            assert_eq!(hit(&w, true), Some(1));
            click(&mut w, "Set 2");
            assert_eq!(hit(&w, true), None);
            assert_eq!(hidden(w.app.controller.document()), [1, 2]);
            w.click(p);
            assert_eq!(w.app.controller.coordinator().undo_len(), 2);
            click(&mut w, "Set 1");
            assert_eq!(hidden(w.app.controller.document()), [2]);
            click(&mut w, "Show all");
            assert!(hidden(w.app.controller.document()).is_empty());
            click(&mut w, "Show all");
            assert_eq!(w.app.controller.coordinator().undo_len(), 4);
            click(&mut w, "Isolate");
            w.click(p);
            assert_eq!(hidden(w.app.controller.document()), [2]);
            let limits = lamynus_core::budget::Limits::default();
            let saved = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            assert_eq!(
                hidden(&lamynus_archive::Archive::decode(&saved, &limits).unwrap()),
                [2]
            );
            w.app.controller.undo().unwrap();
            assert!(hidden(w.app.controller.document()).is_empty());
            w.app.controller.redo().unwrap();
            assert_eq!(hidden(w.app.controller.document()), [2]);
            click(&mut w, "Show all");
            assert!(hidden(w.app.controller.document()).is_empty());
            click(&mut w, "Set 1");
            click(&mut w, "Solo");
            assert_eq!(hidden(w.app.controller.document()), [2]);
            click(&mut w, "Set 1");
            assert_eq!(hit(&w, true), None);
            click(&mut w, "Geometry");
            click(&mut w, "Reveal all face sets");
            assert!(hidden(w.app.controller.document()).is_empty());
            assert_eq!(hit(&w, true), Some(0));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn create_face_sets_from_mask_and_visible_via_buttons_and_cmd() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh, Transform},
                model::Entity,
                sculpt_face_sets as sets, sculpt_mask,
            };
            let mut mesh = Mesh {
                vertices: vec![],
                faces: vec![],
                normals: vec![],
                colors: vec![],
                corner_uvs: vec![],
            };
            for x in [-2., 0., 2.] {
                let v = mesh.vertices.len() as u32;
                mesh.vertices.extend([
                    [x, 0., 0.],
                    [x + 1., 0., 0.],
                    [x + 1., 1., 0.],
                    [x, 1., 0.],
                ]);
                mesh.faces.push(vec![v, v + 1, v + 2, v + 3]);
                mesh.colors.extend([[42, 126, 53, 255]; 4]);
            }
            let weights = [255, 255, 0, 0, 127, 127, 127, 127, 255, 255, 255, 255];
            let mut sheet = Entity::new("Sheet", Geometry::Mesh(mesh.clone()), None);
            let id = sheet.id;
            sheet.extensions.insert(
                sets::SLOT.into(),
                sets::encode_visibility(&mesh, &[2, 4, 9], &[9].into_iter().collect()).unwrap(),
            );
            sheet.extensions.insert(
                sculpt_mask::SLOT.into(),
                sculpt_mask::encode(&mesh, &weights).unwrap(),
            );
            let mut doc = Document::new("Create sets");
            doc.entities.insert(id, sheet);
            let check = |d: &Document, expected: [u32; 3]| {
                let e = &d.entities[&id];
                assert_eq!(e.geometry, Geometry::Mesh(mesh.clone()));
                let labels =
                    sets::decode_visibility(&mesh, e.extension(sets::SLOT).unwrap()).unwrap();
                assert_eq!(labels.ids, expected);
                assert_eq!(labels.hidden, [9].into_iter().collect());
                assert_eq!(
                    sculpt_mask::decode(&mesh, e.extension(sculpt_mask::SLOT).unwrap()).unwrap(),
                    weights
                );
            };
            let click = |w: &mut Window, name: &str| {
                w.frame(vec![]);
                let point = label(&w.frame(vec![]), name);
                w.click(point);
            };
            let cmd = |w: &mut Window, name: &str| {
                w.app.focus_command_editor();
                w.frame(vec![]);
                w.frame(vec![Event::Text(name.into())]);
                w.key(Key::Enter);
                w.frame(vec![]);
            };
            let mut w = Window::with_document(doc.clone());
            cmd(&mut w, "SculptMask");
            click(&mut w, "From mask");
            check(w.app.controller.document(), [10, 4, 9]);
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            click(&mut w, "From visible");
            check(w.app.controller.document(), [11, 11, 9]);
            let limits = lamynus_core::budget::Limits::default();
            let bytes = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            check(
                &lamynus_archive::Archive::decode(&bytes, &limits).unwrap(),
                [11, 11, 9],
            );
            w.app.controller.undo().unwrap();
            check(w.app.controller.document(), [10, 4, 9]);
            w.app.controller.undo().unwrap();
            check(w.app.controller.document(), [2, 4, 9]);
            w.app.controller.redo().unwrap();
            check(w.app.controller.document(), [10, 4, 9]);
            let mut w = Window::with_document(doc.clone());
            cmd(&mut w, "SculptFaceSetFromMask");
            check(w.app.controller.document(), [10, 4, 9]);
            cmd(&mut w, "SculptFaceSetFromVisible");
            check(w.app.controller.document(), [11, 11, 9]);
            click(&mut w, "Set 11");
            let count = w.app.controller.coordinator().undo_len();
            click(&mut w, "From visible");
            click(&mut w, "From mask");
            assert_eq!(w.app.controller.coordinator().undo_len(), count);
            // An unmasked companion still reserves its existing ID. Filter out
            // the point and use exactly one history entry per group operation.
            let mut other = Entity::new("Companion", Geometry::Mesh(mesh.clone()), None);
            let other_id = other.id;
            other.placement = Transform::translation([0., 3., 0.]);
            other.extensions.insert(
                sets::SLOT.into(),
                sets::encode(&mesh, &[20, 21, 22]).unwrap(),
            );
            doc.entities.insert(other_id, other);
            let marker = Entity::new("Marker", Geometry::Point([4., 4., 0.]), None);
            let marker_id = marker.id;
            doc.entities.insert(marker_id, marker);
            let mut w = Window::with_document(doc.clone());
            w.app.select_objects(&[id, other_id, marker_id]).unwrap();
            cmd(&mut w, "SculptFaceSetPaint");
            click(&mut w, "Group (2)");
            click(&mut w, "From mask");
            check(w.app.controller.document(), [23, 4, 9]);
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            assert_eq!(
                w.app.controller.document().entities[&other_id].extensions,
                doc.entities[&other_id].extensions
            );
            click(&mut w, "From visible");
            let current = w.app.controller.document();
            check(current, [24, 24, 9]);
            assert_eq!(
                sets::decode(
                    &mesh,
                    current.entities[&other_id].extension(sets::SLOT).unwrap()
                )
                .unwrap(),
                [24; 3]
            );
            assert_eq!(
                current.entities[&marker_id].extensions,
                doc.entities[&marker_id].extensions
            );
            assert_eq!(w.app.controller.coordinator().undo_len(), 2);
            w.app.controller.undo().unwrap();
            check(w.app.controller.document(), [23, 4, 9]);
            assert_eq!(
                w.app.controller.document().entities[&other_id].extensions,
                doc.entities[&other_id].extensions
            );
            doc.entities
                .get_mut(&id)
                .unwrap()
                .extensions
                .remove(sculpt_mask::SLOT);
            doc.entities.remove(&other_id);
            let mut w = Window::with_document(doc);
            cmd(&mut w, "SculptFaceSetFromMask");
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            cmd(&mut w, "SculptFaceSetFromVisible");
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn blender_catalog_keeps_domains_and_commands_separate() {
    use lamynus_app::sculpt_catalog::{PRESETS, command, enabled, normalize};
    assert_eq!(PRESETS.len(), 85);
    assert_eq!(PRESETS.iter().filter(|p| p.group == "Curves").count(), 12);
    assert_eq!(
        PRESETS
            .iter()
            .filter(|p| p.group == "Grease Pencil")
            .count(),
        9
    );
    let mut ids = std::collections::BTreeSet::new();
    for p in PRESETS {
        assert!(ids.insert((p.group, p.name)));
        if let Some(action) = p.action {
            assert_eq!(command(&format!("Sculpt{}", p.name)), Some(action));
            assert_eq!(command(&action.0.replace(' ', "")), Some(action));
        }
    }
    assert_eq!(enabled().count(), 32);
    assert_eq!(command("SculptDrawFaceSets"), command("SculptFaceSetPaint"));
    assert_eq!(command("SculptDraw"), command("_Sculpt Brush"));
    assert_eq!(command("SculptGrab"), command("Sculpt Drag"));
    assert_eq!(command("SculptComb"), None);
    assert_eq!(command("SculptUnknown"), None);
    assert_eq!(normalize("Xoắn"), normalize("xoan"));
    assert!(
        PRESETS
            .iter()
            .any(|p| p.name == "Twist" && p.matches("xoan"))
    );
}

#[test]
fn library_search_pin_and_restore_across_startup() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let dir = std::env::temp_dir().join(format!("lamynus-brush-test-{}", uuid::Uuid::new_v4()));
            let config = lamynus_app::startup::AppConfig {
                layout_path: Some(dir.join("layout.json")),
                ..Default::default()
            };
            let start = || {
                let mut w = Window {
                    app: MatrixApp::start(&config).unwrap(),
                    ctx: Default::default(),
                };
                for _ in 0..3 {
                    w.frame(vec![]);
                }
                w.enter_sculpt();
                w
            };
            let mut w = start();
            let library = label(&w.frame(vec![]), "Library");
            w.click(library);
            w.frame(vec![]);
            let clay = label(&w.frame(vec![]), "Clay Strips");
            w.click(clay);
            let pin = label(&w.frame(vec![]), "Pin brush");
            w.click(pin);
            w.frame(vec![]);
            drop(w);
            let mut w = start();
            let out = w.frame(vec![]);
            label(&out, "Draw Sharp");
            w.click(label(&out, "Pinned"));
            w.frame(vec![]);
            let out = w.frame(vec![]);
            let clay = label(&out, "Clay Strips");
            w.click(clay);
            label(&w.frame(vec![]), "Sculpt Clay Strips");
            let prompt = label(&w.frame(vec![]), "Find a brush");
            w.click(prompt);
            w.frame(vec![Event::Text("xoan".into())]);
            let twist = label(&w.frame(vec![]), "Twist");
            w.click(twist);
            label(&w.frame(vec![]), "Sculpt Twist");
            let unpin = label(&w.frame(vec![]), "Unpin brush");
            w.click(unpin);
            let saved: serde_json::Value =
                serde_json::from_slice(&std::fs::read(dir.join("sculpt.json")).unwrap()).unwrap();
            assert_eq!(saved["library"], false);
            assert!(
                saved["pins"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|s| s != "Sculpt Twist")
            );
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            drop(w);
            std::fs::remove_dir_all(dir).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn auto_split_face_sets_matches_commands_preserves_mask_and_groups_undo() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh, Transform},
                model::Entity,
                sculpt_face_sets as sets, sculpt_mask,
            };
            let mesh = Mesh {
                vertices: vec![
                    [0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.],
                    [1., 1., 1.], [0., 1., 1.], [2., 0., 0.], [3., 0., 0.],
                    [2., 1., 0.], [1., 2., 1.],
                ],
                faces: vec![vec![0, 1, 2, 3], vec![3, 2, 4, 5], vec![6, 7, 8], vec![5, 4, 9]],
                colors: vec![[22, 81, 206, 255]; 10],
                normals: vec![],
                corner_uvs: vec![],
            };
            let mut e = Entity::new("Folds", Geometry::Mesh(mesh.clone()), None);
            let id = e.id;
            let mask = sculpt_mask::encode(&mesh, &[255; 10]).unwrap();
            e.extensions.insert(sculpt_mask::SLOT.into(), mask.clone());
            e.extensions.insert(
                sets::SLOT.into(),
                sets::encode_visibility(&mesh, &[5, 6, 7, 2], &[2].into_iter().collect()).unwrap(),
            );
            let mut doc = Document::new("Initialize sets");
            doc.entities.insert(id, e);
            let read = |d: &Document| {
                let e = &d.entities[&id];
                assert_eq!(e.geometry, Geometry::Mesh(mesh.clone()));
                assert_eq!(e.extension(sculpt_mask::SLOT), Some(&mask));
                let s = sets::decode_visibility(&mesh, e.extension(sets::SLOT).unwrap()).unwrap();
                assert_eq!(s.hidden, [2].into_iter().collect());
                s.ids
            };
            let click = |w: &mut Window, name: &str| {
                w.frame(vec![]);
                let point = label(&w.frame(vec![]), name);
                w.click(point);
            };
            let cmd = |w: &mut Window, name: &str| {
                w.app.focus_command_editor();
                w.frame(vec![]);
                w.frame(vec![Event::Text(name.into())]);
                w.key(Key::Enter);
                w.frame(vec![]);
            };
            let mut w = Window::with_document(doc.clone());
            cmd(&mut w, "SculptFaceSetPaint");
            click(&mut w, "Auto split");
            click(&mut w, "By islands");
            assert_eq!(read(w.app.controller.document()), [1, 1, 3, 2]);
            click(&mut w, "By angle");
            assert_eq!(read(w.app.controller.document()), [1, 3, 4, 2]);
            click(&mut w, "By angle");
            assert_eq!(w.app.controller.coordinator().undo_len(), 2);
            let limits = lamynus_core::budget::Limits::default();
            let bytes = lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            assert_eq!(read(&lamynus_archive::Archive::decode(&bytes, &limits).unwrap()), [1, 3, 4, 2]);
            w.app.controller.undo().unwrap();
            assert_eq!(read(w.app.controller.document()), [1, 1, 3, 2]);
            w.app.controller.redo().unwrap();
            assert_eq!(read(w.app.controller.document()), [1, 3, 4, 2]);
            let mut w = Window::with_document(doc.clone());
            cmd(&mut w, "SculptFaceSetsByIslands");
            assert_eq!(read(w.app.controller.document()), [1, 1, 3, 2]);
            cmd(&mut w, "SculptFaceSetsByAngle");
            assert_eq!(read(w.app.controller.document()), [1, 3, 4, 2]);
            let mut other = Entity::new("Second", Geometry::Mesh(mesh.clone()), None);
            let second = other.id;
            other.placement = Transform::translation([4., 0., 0.]);
            doc.entities.insert(second, other);
            let mut w = Window::with_document(doc);
            w.app.select_objects(&[id, second]).unwrap();
            cmd(&mut w, "SculptFaceSetPaint");
            click(&mut w, "Group (2)");
            click(&mut w, "Auto split");
            click(&mut w, "By islands");
            let d = w.app.controller.document();
            let a = read(d);
            let b = sets::decode(&mesh, d.entities[&second].extension(sets::SLOT).unwrap()).unwrap();
            assert_eq!(a[0], a[1]);
            assert_ne!(a[0], a[2]);
            assert_eq!(a[3], 2);
            assert_eq!(b[0], b[1]);
            assert_eq!(b[1], b[3]);
            assert_ne!(b[0], b[2]);
            assert!(b.iter().all(|v| !a.contains(v)));
            assert_eq!(w.app.controller.coordinator().undo_len(), 1);
            w.app.controller.undo().unwrap();
            assert_eq!(read(w.app.controller.document()), [5, 6, 7, 2]);
            assert!(w.app.controller.document().entities[&second].extension(sets::SLOT).is_none());
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn boundaries_uv_and_material_split_through_ui_cmd_and_group() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                exchange::RenderMaterial,
                geometry::{Geometry, Mesh, Transform},
                identity::MaterialId,
                model::Entity,
                rhino_semantics::{MeshUv, set_mesh_uv},
                sculpt_face_sets::{self as sets, materials},
                sculpt_mask,
            };
            let limits = lamynus_core::budget::Limits::default();
            let mut doc = Document::new("Face boundaries");
            let gold = MaterialId::new();
            let silver = MaterialId::new();
            for (id, name) in [(gold, "Gold A"), (silver, "Silver B")] {
                doc.exchange.materials.insert(id, RenderMaterial {
                    id, name: name.into(), diffuse: [120, 120, 120, 255],
                });
            }
            let mesh = Mesh {
                vertices: (0..10).map(|i| [(i % 5) as f64, (i / 5) as f64, 0.]).collect(),
                faces: (0..4).map(|i| vec![i, i+1, i+6, i+5]).collect(),
                normals: vec![], colors: vec![[77,55,19,255];10], corner_uvs: vec![],
            };
            let mut uv = MeshUv {
                corners: mesh.faces.iter().flatten().map(|&i| [(i%5) as f64,(i/5) as f64]).collect(),
                uvs: vec![], material: String::new(), pbr: Default::default(),
            };
            uv.corners[4][0] += 1.;
            let mut e = Entity::new("Strip", Geometry::Mesh(mesh.clone()), None);
            let id = e.id;
            e.attributes.material_source = 1;
            e.attributes.material = Some(gold);
            set_mesh_uv(&mut e, &uv, &limits).unwrap();
            let mask = sculpt_mask::encode(&mesh, &[255;10]).unwrap();
            let slots = [Some(gold), Some(silver), None, None];
            e.extensions.insert(materials::SLOT.into(), materials::encode(&mesh,&slots).unwrap());
            e.extensions.insert(sculpt_mask::SLOT.into(), mask.clone());
            e.extensions.insert(sets::SLOT.into(), sets::encode_visibility(&mesh, &[8,8,7,9], &[9].into_iter().collect()).unwrap());
            doc.entities.insert(id, e);
            let read = |d: &Document| {
                let e = &d.entities[&id];
                assert_eq!(e.geometry, Geometry::Mesh(mesh.clone()));
                assert_eq!(e.attributes.material, Some(gold));
                assert_eq!(e.extension(sculpt_mask::SLOT), Some(&mask));
                let state = sets::decode_visibility(&mesh, e.extension(sets::SLOT).unwrap()).unwrap();
                assert_eq!(state.hidden, [9].into_iter().collect());
                state.ids
            };
            let click = |w: &mut Window, name: &str| {
                w.frame(vec![]);
                let point = label(&w.frame(vec![]), name);
                w.click(point);
            };
            let cmd = |w: &mut Window, name: &str| {
                w.app.focus_command_editor();
                w.frame(vec![]);
                w.frame(vec![Event::Text(name.into())]);
                w.key(Key::Enter);
                w.frame(vec![]);
            };
            let mut w = Window::with_document(doc.clone());
            cmd(&mut w, "SculptFaceSetPaint");
            click(&mut w, "Auto split");
            for (button, command, expected) in [
                ("By sets", "SculptFaceSetsByBoundaries", [1,1,2,9]),
                ("By UV", "SculptFaceSetsByUV", [1,2,2,9]),
                ("By material", "SculptFaceSetsByMaterial", [1,2,3,9]),
            ] {
                click(&mut w, button);
                assert_eq!(read(w.app.controller.document()), expected);
                assert_eq!(w.app.controller.coordinator().undo_len(), 1);
                w.app.controller.undo().unwrap();
                assert_eq!(read(w.app.controller.document()), [8,8,7,9]);
                let mut via = Window::with_document(doc.clone());
                cmd(&mut via, command);
                assert_eq!(read(via.app.controller.document()), expected);
                let bytes = lamynus_archive::Archive::encode(via.app.controller.document(), &limits).unwrap();
                let saved = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
                assert_eq!(read(&saved), expected);
                assert_eq!(materials::decode(&mesh, saved.entities[&id].extension(materials::SLOT).unwrap()).unwrap(), slots);
            }
            click(&mut w, "Face slots");
            click(&mut w, "Silver B");
            let current = &w.app.controller.document().entities[&id];
            assert_eq!(materials::decode(&mesh, current.extension(materials::SLOT).unwrap()).unwrap(), [Some(silver), Some(silver), Some(silver), None]);
            click(&mut w, "By material");
            assert_eq!(read(w.app.controller.document()), [1,1,1,9]);
            click(&mut w, "Face slots");
            click(&mut w, "Use mesh on all");
            assert!(w.app.controller.document().entities[&id].extension(materials::SLOT).is_none());
            w.app.controller.undo().unwrap();
            assert!(w.app.controller.document().entities[&id].extension(materials::SLOT).is_some());
            let mut plain = Entity::new("No maps", Geometry::Mesh(mesh.clone()), None);
            plain.placement = Transform::translation([0., 4., 0.]);
            let other = plain.id;
            let mut missing = Document::new("Missing maps");
            missing.entities.insert(other, plain.clone());
            let mut empty = Window::with_document(missing);
            for command in ["SculptFaceSetsByBoundaries", "SculptFaceSetsByUV", "SculptFaceSetsByMaterial"] {
                cmd(&mut empty, command);
                assert_eq!(empty.app.controller.coordinator().undo_len(), 0);
            }
            plain.extensions.insert(sets::SLOT.into(),sets::encode(&mesh,&[1,1,1,1]).unwrap());
            doc.entities.insert(other, plain);
            let mut group = Window::with_document(doc.clone());
            group.app.select_objects(&[id, other]).unwrap();
            cmd(&mut group, "SculptFaceSetPaint");
            click(&mut group, "Group (2)");
            click(&mut group, "Auto split");
            click(&mut group, "By UV");
            assert_eq!(read(group.app.controller.document()), [2,3,3,9]);
            assert_eq!(group.app.controller.document().entities[&other], doc.entities[&other]);
            assert_eq!(group.app.controller.coordinator().undo_len(), 1);
            group.app.controller.undo().unwrap();
            assert_eq!(read(group.app.controller.document()), [8,8,7,9]);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn edge_marks_restore_erased_borders_through_panel_cmd_and_group_undo() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use lamynus_core::{
                geometry::{Geometry, Mesh, Transform},
                model::Entity,
                sculpt_face_sets::{
                    self as sets,
                    edges::{self, Kind, Marks},
                },
                sculpt_mask,
            };
            let mesh = Mesh {
                vertices: (0..10)
                    .map(|i| [(i % 5) as f64, (i / 5) as f64, 0.])
                    .collect(),
                faces: (0..4).map(|i| vec![i, i + 1, i + 6, i + 5]).collect(),
                normals: vec![],
                colors: vec![[55, 88, 111, 255]; 10],
                corner_uvs: vec![],
            };
            let mut e = Entity::new("Panels", Geometry::Mesh(mesh.clone()), None);
            let id = e.id;
            let mask = sculpt_mask::encode(&mesh, &[127; 10]).unwrap();
            e.extensions.insert(sculpt_mask::SLOT.into(), mask.clone());
            e.extensions.insert(
                sets::SLOT.into(),
                sets::encode_visibility(&mesh, &[8, 8, 7, 9], &[9].into_iter().collect()).unwrap(),
            );
            let mut doc = Document::new("Edge marks");
            doc.entities.insert(id, e);
            let read = |d: &Document| {
                let e = &d.entities[&id];
                assert_eq!(e.geometry, Geometry::Mesh(mesh.clone()));
                assert_eq!(e.extension(sculpt_mask::SLOT), Some(&mask));
                let state =
                    sets::decode_visibility(&mesh, e.extension(sets::SLOT).unwrap()).unwrap();
                assert_eq!(state.hidden, [9].into_iter().collect());
                state.ids
            };
            let click = |w: &mut Window, name: &str| {
                w.frame(vec![]);
                let output = w.frame(vec![]);
                let right = w.app.view_rects[&ViewId::Perspective].right();
                let p = label_in(
                    &output,
                    name,
                    egui::Rect::from_min_max(egui::pos2(right, 0.), egui::pos2(1280., 720.)),
                );
                w.click(p);
            };
            let cmd = |w: &mut Window, name: &str| {
                w.app.focus_command_editor();
                w.frame(vec![]);
                w.frame(vec![Event::Text(name.into())]);
                w.key(Key::Enter);
                w.frame(vec![]);
            };
            for (kind, name) in [
                (Kind::Sharp, "Sharp"),
                (Kind::Crease, "Crease"),
                (Kind::Bevel, "Bevel"),
            ] {
                let command = format!("SculptFaceSetsBy{name}");
                let mut w = Window::with_document(doc.clone());
                cmd(&mut w, "SculptFaceSetPaint");
                click(&mut w, "Auto split");
                click(&mut w, "Edges");
                click(&mut w, name);
                click(&mut w, &format!("Split by {name}"));
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                click(&mut w, "Mark borders");
                click(&mut w, "Mark borders");
                assert_eq!(w.app.controller.coordinator().undo_len(), 1);
                assert_eq!(read(w.app.controller.document()), [8, 8, 7, 9]);
                let ext = w.app.controller.document().entities[&id]
                    .extension(edges::SLOT)
                    .unwrap()
                    .clone();
                let marks = Marks::decode(&mesh, &ext).unwrap();
                assert_eq!(marks.weight([7, 2], kind), 100);
                assert_eq!(marks.weight([3, 8], kind), 0);
                cmd(&mut w, "SculptFaceSetFromVisible");
                assert_eq!(read(w.app.controller.document()), [10, 10, 10, 9]);
                click(&mut w, "Auto split");
                click(&mut w, "Edges");
                click(&mut w, &format!("Split by {name}"));
                assert_eq!(read(w.app.controller.document()), [1, 1, 2, 9]);
                assert_eq!(w.app.controller.coordinator().undo_len(), 3);
                w.app.controller.undo().unwrap();
                assert_eq!(read(w.app.controller.document()), [10, 10, 10, 9]);
                let limits = lamynus_core::budget::Limits::default();
                let bytes =
                    lamynus_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
                let reopened = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
                assert_eq!(reopened.entities[&id].extension(edges::SLOT), Some(&ext));
                let mut w = Window::with_document(reopened);
                cmd(&mut w, &command);
                cmd(&mut w, &command);
                assert_eq!(read(w.app.controller.document()), [1, 1, 2, 9]);
                assert_eq!(w.app.controller.coordinator().undo_len(), 1);
                click(&mut w, "Clear marks");
                assert!(
                    w.app.controller.document().entities[&id]
                        .extension(edges::SLOT)
                        .is_none()
                );
                w.app.controller.undo().unwrap();
                assert_eq!(
                    w.app.controller.document().entities[&id].extension(edges::SLOT),
                    Some(&ext)
                );
            }
            let mut second = Entity::new("No channel", Geometry::Mesh(mesh.clone()), None);
            second.placement = Transform::translation([0., 4., 0.]);
            second.extensions.insert(
                sets::SLOT.into(),
                sets::encode(&mesh, &[1, 1, 1, 1]).unwrap(),
            );
            let other = second.id;
            doc.entities.insert(other, second);
            let mut group = Window::with_document(doc.clone());
            group.app.select_objects(&[id, other]).unwrap();
            cmd(&mut group, "SculptFaceSetPaint");
            click(&mut group, "Group (2)");
            click(&mut group, "Auto split");
            click(&mut group, "Edges");
            click(&mut group, "Mark borders");
            cmd(&mut group, "SculptFaceSetsBySharp");
            assert_eq!(read(group.app.controller.document()), [2, 2, 3, 9]);
            assert_eq!(
                group.app.controller.document().entities[&other],
                doc.entities[&other]
            );
            assert_eq!(group.app.controller.coordinator().undo_len(), 2);
            group.app.controller.undo().unwrap();
            assert_eq!(read(group.app.controller.document()), [8, 8, 7, 9]);
            group.app.controller.undo().unwrap();
            assert!(
                group.app.controller.document().entities[&id]
                    .extension(edges::SLOT)
                    .is_none()
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn cmd_selects_the_same_eight_brush_presets_as_the_shelf() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            let mut w = Window::new();
            for name in [
                "Twist", "Brush", "Crease", "Flatten", "Inflate", "Pinch", "Smooth", "Drag",
            ] {
                w.app.focus_command_editor();
                w.frame(vec![]);
                w.frame(vec![Event::Text(format!("Sculpt{name}"))]);
                w.key(Key::Enter);
                let output = w.frame(vec![]);
                let canvas = w.app.view_rects[&ViewId::Perspective];
                assert!(label(&output, &format!("Sculpt {name}")).x > canvas.right());
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
