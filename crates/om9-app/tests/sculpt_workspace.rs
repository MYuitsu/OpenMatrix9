// SPDX-License-Identifier: LGPL-2.1-or-later
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use om9_app::ui::MatrixApp;
use om9_core::model::Document;
use om9_scene::workspace::{DisplayMode, ViewId};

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
    use om9_core::{
        geometry::{Geometry, Transform},
        model::Entity,
    };
    let mut doc = Document::new("rotated compass");
    let mut mesh = Entity::new(
        "Rotated sphere",
        Geometry::Mesh(om9_core::settings::sphere([0.; 3], 9., 24).unwrap()),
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
    use om9_core::{
        geometry::{Geometry, Transform},
        model::Entity,
    };
    use om9_scene::camera::{Projection, Viewport};
    let (s, c) = 35_f64.to_radians().sin_cos();
    let pivot = [4., 7., -2.];
    let placement = Transform([
        [1.2 * c, 0., 0.9 * s, pivot[0]],
        [0., 1.1, 0., pivot[1]],
        [-1.2 * s, 0., 0.9 * c, pivot[2]],
        [0., 0., 0., 1.],
    ]);
    let geometry = Geometry::Mesh(om9_core::settings::sphere([0.; 3], 12., 64).unwrap());
    let mut mesh = Entity::new("Tilted ellipsoid", geometry.clone(), None);
    mesh.placement = placement;
    let id = mesh.id;
    let mut doc = Document::new("Compass focus");
    doc.entities.insert(id, mesh);
    let mut w = Window::with_document(doc);
    let canvas = w.enter_sculpt();
    let camera = &mut w.app.controller.workspace.views.get_mut(&ViewId::Perspective)
        .unwrap().camera;
    camera.target = pivot;
    camera.eye = [pivot[0], pivot[1] - 45., pivot[2]];
    camera.up = [0., 0., 1.];
    // Zoom in so the ellipsoid covers the controls, including the lower left corner.
    let projection = Projection::Orthographic { vertical_span_mm: 8. };
    camera.projection = projection;
    camera.revision += 1;
    let out = w.frame(vec![]);
    let x = label_in(&out, "X", canvas);
    w.stroke(x, x + egui::vec2(45., -18.));
    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
    assert_eq!(
        w.app.controller.workspace.views[&ViewId::Perspective].camera.eye,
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
            camera.project(std::array::from_fn(|i| pivot[i] + x*right[i] + y*up[i] + z*direction[i]), viewport)
                .unwrap().unwrap().screen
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
    use om9_app::gpu_viewport::scene_camera;
    use om9_render::{LayerPoint, Renderer};
    use om9_scene::{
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
    ].map(|(point, colour)| LayerPoint { point, colour, size: 1. });
    let mut render = |camera: &Camera| {
        gpu.render_layers(&[], &[], &markers, scene_camera(camera), 128, 128).unwrap()
    };
    let mut workspace = Workspace::new();
    let view = workspace.views.get_mut(&ViewId::Perspective).unwrap();
    // Match the framing of OM9's three standard ortho views at the origin.
    view.camera = Camera::perspective([60., -80., 0.], [0.; 3], [0., 0., 1.],
        2. * (41_f64 / 200.).atan()).unwrap();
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
        assert!(actual.pixels == reference.pixels, "{preset:?} differs from the CAD view");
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
            let before = w.app.controller.workspace.views[&ViewId::Perspective].camera.clone();
            w.click(label_in(&out, "Z", canvas));
            let after = &w.app.controller.workspace.views[&ViewId::Perspective].camera;
            assert_eq!(after.target, before.target);
            assert_eq!(after.up, [0., 1., 0.]);
            assert_eq!(after.eye[..2], before.target[..2]);
            let distance = (0..3).map(|i| (before.eye[i] - before.target[i]).powi(2))
                .sum::<f64>().sqrt();
            assert!((after.eye[2] - before.target[2] - distance).abs() < 1e-8);
            use om9_scene::camera::Projection;
            let Projection::Perspective { vertical_fov_rad } = before.projection else { panic!("initial perspective") };
            let Projection::Orthographic { vertical_span_mm } = after.projection else { panic!("expected top view") };
            assert!((vertical_span_mm - 2. * distance * (vertical_fov_rad / 2.).tan()).abs() < 1e-8);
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
        .unwrap().join().unwrap();
}

#[test]
fn density_controls_change_real_geometry_and_keep_hierarchy_after_reopen() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use om9_core::{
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
            let base = om9_core::settings::revolve_profile(&profile, 24).unwrap();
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
            let bytes = om9_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            let reopened = om9_archive::Archive::decode(&bytes, &limits).unwrap();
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
            let bytes = om9_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
            let saved = om9_archive::Archive::decode(&bytes, &limits).unwrap();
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
        use om9_core::{geometry::Geometry,model::Entity,sculpt_levels::{self,Levels}};
        let profile=(0..=24).map(|i|{let a=std::f64::consts::PI*i as f64/24.;(8.*a.sin(),-8.*a.cos())}).collect::<Vec<_>>();
        let fine=om9_core::settings::revolve_profile(&profile,64).unwrap();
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
            use om9_core::{
                geometry::{Geometry, Transform},
                model::Entity,
            };
            use std::collections::BTreeMap;
            let original = om9_core::settings::sphere([0.; 3], 18., 48).unwrap();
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
    let category_bottom = w.app.main_category_rect(11).unwrap().bottom();
    let sculpt_icon = w
        .app
        .rail_icon_rects
        .iter()
        .filter(|r| r.top() >= category_bottom)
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
            use om9_core::{geometry::Geometry, model::Entity};
            let mut original = om9_core::settings::sphere([0.; 3], 18., 48).unwrap();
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
fn eight_brushes_edit_front_surface_with_one_undo_per_stroke() {
    std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| {
            use om9_core::{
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
            for brush in [
                "Brush", "Crease", "Flatten", "Inflate", "Pinch", "Smooth", "Twist", "Drag",
            ] {
                let pos = label(&w.frame(vec![]), brush);
                w.click(pos);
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
                let limits = om9_core::budget::Limits::default();
                let bytes =
                    om9_archive::Archive::encode(w.app.controller.document(), &limits).unwrap();
                let reopened = om9_archive::Archive::decode(&bytes, &limits).unwrap();
                assert_eq!(reopened.entities[&id].geometry, Geometry::Mesh(edited));
                w.app.controller.undo().unwrap();
            }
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
            use om9_core::geometry::Geometry;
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
