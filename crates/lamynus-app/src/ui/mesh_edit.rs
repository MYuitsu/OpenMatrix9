// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::session::mesh_edit::Mode;
impl MatrixApp {
    pub(super) fn mesh_edit_view(
        &mut self,
        painter: &egui::Painter,
        camera: &Camera,
        viewport: Viewport,
        response: &egui::Response,
    ) {
        let Some(edit) = self.controller.mesh_edit.as_ref() else {
            return;
        };
        if self.controller.validate_context(&edit.context).is_err() {
            return;
        }
        let Ok(projector) = camera.projector(viewport) else {
            return;
        };
        let cursor = response.hover_pos().filter(|_| response.hovered());
        let mut best = None;
        let mut rank = (8.0f32, f64::INFINITY);
        for target in &edit.targets {
            let project = |i: u32| {
                let p = projector.project(target.points[i as usize]).ok()??;
                Some((egui::pos2(p.screen[0] as f32, p.screen[1] as f32), p.depth))
            };
            for (i, _) in target.points.iter().enumerate() {
                let i = i as u32;
                let selected = edit.picks.contains(&(target.id, i));
                if !selected && edit.mode != Mode::Vertices {
                    continue;
                }
                let Some((v, z)) = project(i) else {
                    continue;
                };
                if selected {
                    painter.circle_filled(v, 4., Color32::YELLOW);
                }
                if edit.mode == Mode::Vertices
                    && let Some(p) = cursor
                    && (v.distance(p), z) < rank
                {
                    rank = (v.distance(p), z);
                    best = Some((target.id, [i, i], v, v));
                }
            }
            if !matches!(edit.mode, Mode::Hole | Mode::Naked) {
                continue;
            }
            for &[a, b] in &target.edges {
                let (Some((u, z)), Some((v, w))) = (project(a), project(b)) else {
                    continue;
                };
                let selected =
                    edit.picks.contains(&(target.id, a)) && edit.picks.contains(&(target.id, b));
                painter.line_segment(
                    [u, v],
                    Stroke::new(
                        1.5,
                        if selected {
                            Color32::YELLOW
                        } else {
                            theme::ACCENT
                        },
                    ),
                );
                let Some(p) = cursor else {
                    continue;
                };
                let d = v - u;
                if d.length_sq() < 1e-6 {
                    continue;
                }
                let t = ((p - u).dot(d) / d.length_sq()).clamp(0., 1.);
                let next = ((u + d * t).distance(p), z + (w - z) * t as f64);
                if next < rank {
                    rank = next;
                    best = Some((target.id, [a, b], u, v));
                }
            }
        }
        if let Some((id, pair, u, v)) = best {
            if u == v {
                painter.circle_stroke(u, 5., Stroke::new(2., Color32::YELLOW));
            } else {
                painter.line_segment([u, v], Stroke::new(3., Color32::YELLOW));
            }
            if response.clicked() {
                let r = self.controller.pick_mesh_component(id, pair);
                self.feedback(r);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_mouse::{click, press, utility};
    use super::*;
    use lamynus_core::{
        geometry::{Geometry, Mesh, Transform},
        model::Entity,
    };
    fn object(mut mesh: Mesh) -> MatrixApp {
        let mut doc = Document::with_template_tolerance("repair");
        for p in &mut mesh.vertices {
            p[0] -= 3.;
        }
        let mut e = Entity::new("mesh", Geometry::Mesh(mesh), doc.current_layer);
        e.placement = Transform::translation([3., 0., 2.]);
        doc.entities.insert(e.id, e);
        MatrixApp::new(doc).unwrap()
    }
    fn at(app: &MatrixApp, p: Point3) -> Pos2 {
        let r = app.view_rects[&ViewId::LookingDown];
        let vp = Viewport {
            origin: [r.min.x as f64, r.min.y as f64],
            size: [r.width() as f64, r.height() as f64],
        };
        let v = app.controller.workspace.views[&ViewId::LookingDown]
            .camera
            .project(p, vp)
            .unwrap()
            .unwrap();
        egui::pos2(v.screen[0] as f32, v.screen[1] as f32)
    }
    fn current(app: &MatrixApp) -> &Mesh {
        let Geometry::Mesh(m) = &app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap()
            .geometry
        else {
            panic!()
        };
        m
    }
    #[test]
    fn apply_mesh_uvn_mouse_source_confirm_target_and_cmd_reversed_normal() {
        use lamynus_core::{budget::Limits, surface_kernel};
        let limits = Limits::default();
        for mouse in [true, false] {
            let mut doc = Document::with_template_tolerance("apply UVN");
            let mut source = Entity::new(
                "relief",
                Geometry::Mesh(Mesh {
                    vertices: vec![
                        [0., 0., 0.],
                        [4., 0., 0.],
                        [4., 4., 0.],
                        [0., 4., 0.],
                        [2., 2., 1.],
                    ],
                    faces: vec![vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4]],
                    colors: vec![],
                    normals: vec![],
                    corner_uvs: vec![[0.25, 0.5]; 12],
                }),
                doc.current_layer,
            );
            source.placement = Transform::translation([-8., -2., 0.]);
            let mut s = surface_kernel::plane([0.; 3], [1., 0., 0.], [0., 1., 0.], 8., 6., &limits)
                .unwrap();
            s.poles[3][2] = 2.;
            s.reversed = !mouse;
            let mut target = Entity::new("target", Geometry::Surface(s.clone()), doc.current_layer);
            target.placement = Transform::translation([2., -3., 5.]);
            doc.entities.insert(source.id, source.clone());
            doc.entities.insert(target.id, target.clone());
            let mut app = MatrixApp::new(doc).unwrap();
            app.controller.workspace.active = ViewId::LookingDown;
            let ctx = egui::Context::default();
            if mouse {
                utility(&mut app, &ctx, 20);
                let pos = at(&app, [-6., -2., 0.]);
                click(&mut app, &ctx, pos);
                assert!(
                    app.controller.selected().contains(&source.id),
                    "{} {}",
                    app.controller.prompt(),
                    app.transcript.history()
                );
                press(&mut app, &ctx, pos, egui::PointerButton::Secondary);
                assert!(
                    app.controller.awaiting_uvn_surface(),
                    "{}",
                    app.transcript.history()
                );
                let pos = at(&app, [2., 0., 5.]);
                click(&mut app, &ctx, pos);
            } else {
                app.controller.select_objects(&[source.id]).unwrap();
                app.controller.submit("ApplyMeshUVN").unwrap();
                assert!(app.controller.apply_mesh_uvn(source.id).is_err());
                assert_eq!(app.controller.coordinator().undo_len(), 0);
                app.controller.select_objects(&[target.id]).unwrap();
                app.controller.submit("").unwrap();
            }
            assert_eq!(
                app.controller.coordinator().undo_len(),
                1,
                "{} {}",
                app.controller.prompt(),
                app.transcript.history()
            );
            assert_eq!(app.controller.document().entities[&target.id], target);
            let mapped = &app.controller.document().entities[&source.id];
            let Geometry::Mesh(m) = &mapped.geometry else {
                panic!()
            };
            assert_eq!(m.corner_uvs, vec![[0.25, 0.5]; 12]);
            assert_eq!(
                mapped.placement.point(m.vertices[0]).unwrap(),
                [2., -3., 5.]
            );
            assert_eq!(
                mapped.placement.point(m.vertices[2]).unwrap(),
                [10., 3., 7.]
            );
            assert_eq!(
                mapped.placement.point(m.vertices[1]).unwrap(),
                [10., -3., 5.]
            );
            assert_eq!(mapped.placement.point(m.vertices[3]).unwrap(), [2., 3., 5.]);
            let normal = surface_kernel::normal(&s, 0.5, 0.5, &limits).unwrap();
            let p = mapped.placement.point(m.vertices[4]).unwrap();
            for i in 0..3 {
                let expected = [6., 0., 5.5][i] + if mouse { normal[i] } else { -normal[i] };
                assert!((p[i] - expected).abs() < 1e-8);
            }
            let after = m.clone();
            app.controller.undo().unwrap();
            assert_eq!(
                app.controller.document().entities[&source.id].geometry,
                source.geometry
            );
            app.controller.redo().unwrap();
            assert_eq!(
                app.controller.document().entities[&source.id].geometry,
                Geometry::Mesh(after.clone())
            );
            if mouse {
                app.controller.undo().unwrap();
                app.controller.select_objects(&[source.id]).unwrap();
                test_mouse::repeat_utility(&mut app, &ctx, 20);
                app.controller.select_objects(&[target.id]).unwrap();
                app.controller.submit("").unwrap();
                assert_eq!(
                    app.controller.document().entities[&source.id].geometry,
                    Geometry::Mesh(after)
                );
            }
        }
    }

    #[test]
    fn mesh_hole_menu_pick_one_rim_cmd_cancel_and_all() {
        let mut app = object(Mesh {
            vertices: vec![
                [-6., -4., 0.],
                [6., -4., 0.],
                [6., 4., 0.],
                [-6., 4., 0.],
                [-5., -3., 3.],
                [5., -3., 3.],
                [5., 3., 3.],
                [-5., 3., 3.],
            ],
            faces: vec![
                vec![0, 1, 5, 4],
                vec![1, 2, 6, 5],
                vec![2, 3, 7, 6],
                vec![3, 0, 4, 7],
            ],
            colors: vec![],
            normals: vec![],
            corner_uvs: vec![],
        });
        let id = *app.controller.document().entities.keys().next().unwrap();
        let ctx = egui::Context::default();
        let before = current(&app).clone();
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            15,
            |_| {},
            |app| {
                let pos = at(app, [0., -3., 5.]);
                click(app, &ctx, pos);
            },
            |app| {
                assert_eq!(current(app).faces.len(), 6);
                assert!(current(app).faces[4..].iter().flatten().all(|&i| i >= 4));
            },
        );
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            16,
            |app| app.controller.select_objects(&[id]).unwrap(),
            |_| {},
            |app| assert_eq!(current(app).faces.len(), 8),
        );
        app.controller.clear_selection();
        utility(&mut app, &ctx, 15);
        assert!(
            app.controller.prompt().contains("boundary"),
            "{}",
            app.transcript.history()
        );
        let pos = at(&app, [0., -3., 5.]);
        click(&mut app, &ctx, pos);
        assert_eq!(current(&app).faces.len(), 6, "{}", app.transcript.history());
        assert!(current(&app).faces[4..].iter().flatten().all(|&i| i >= 4));
        app.controller.undo().unwrap();
        assert_eq!(current(&app), &before);
        app.controller.redo().unwrap();
        assert_eq!(current(&app).faces.len(), 6);
        app.controller.undo().unwrap();
        app.controller.submit("FillMeshHole").unwrap();
        app.controller.submit("Esc").unwrap();
        assert_eq!(current(&app), &before);
        app.controller.select_objects(&[id]).unwrap();
        utility(&mut app, &ctx, 16);
        assert_eq!(current(&app).faces.len(), 8, "{}", app.transcript.history());
        let all = current(&app).clone();
        app.controller.undo().unwrap();
        app.controller.select_objects(&[]).unwrap();
        app.controller.submit("FillMeshHoles").unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("").unwrap();
        assert_eq!(current(&app), &all);
        assert_eq!(app.controller.coordinator().undo_len(), 1);
    }
    #[test]
    fn align_mesh_menu_naked_edges_confirm_distance_and_vertex_cmd() {
        let mut app = object(Mesh {
            vertices: vec![
                [-1., -4., 0.],
                [-1., 4., 0.],
                [-6., 0., 0.],
                [1., -4., 0.],
                [6., 0., 0.],
                [1., 4., 0.],
            ],
            faces: vec![vec![0, 1, 2], vec![3, 4, 5]],
            colors: vec![],
            normals: vec![],
            corner_uvs: vec![],
        });
        let ctx = egui::Context::default();
        let before = current(&app).clone();
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            17,
            |_| {},
            |app| {
                for x in [-1., 1.] {
                    let p = at(app, [x, -4., 2.]);
                    click(app, &ctx, p);
                }
                app.controller.submit("").unwrap();
                app.controller.submit("Distance=2.1").unwrap();
            },
            |app| {
                let m = current(app);
                assert_eq!(m.vertices[0], [-3., -4., 0.]);
                assert_eq!(m.vertices[0], m.vertices[3]);
            },
        );
        for edges in [true, false] {
            if edges {
                utility(&mut app, &ctx, 17);
                let opt = app
                    .command_option_token_rect("NakedEdges")
                    .unwrap()
                    .center();
                click(&mut app, &ctx, opt);
                assert!(app.controller.mesh_edit.as_ref().unwrap().mode == Mode::Naked);
            } else {
                app.controller.submit("AlignMeshVertices").unwrap();
            }
            for x in [-1., 1.] {
                let p = at(&app, [x, if edges { 0. } else { -4. }, 2.]);
                click(&mut app, &ctx, p);
            }
            let p = at(&app, [0., 0., 2.]);
            press(&mut app, &ctx, p, egui::PointerButton::Secondary);
            assert!(
                app.controller.prompt().contains("Distance"),
                "{} {}",
                app.controller.prompt(),
                app.transcript.history()
            );
            assert!(app.controller.submit("0").is_err());
            assert_eq!(current(&app), &before);
            app.controller.submit("Distance=2.1").unwrap();
            let m = current(&app);
            assert_eq!(m.vertices[0], [-3., -4., 0.]);
            assert_eq!(m.vertices[0], m.vertices[3]);
            assert_eq!(m.vertices[1] == m.vertices[5], edges);
            assert_eq!(m.faces, before.faces);
            app.controller.undo().unwrap();
            assert_eq!(current(&app), &before);
        }
    }
}

#[test]
fn show_z_buffer_utility_toggles_current_view_without_editing() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("Display")).unwrap();
    let ctx = egui::Context::default();
    let active = app.controller.workspace.active;
    let mode = app.controller.workspace.views[&active].mode;
    test_mouse::utility(&mut app, &ctx, 14);
    assert!(app.controller.z_buffer_views.contains(&active));
    assert_eq!(app.controller.z_buffer_views.len(), 1);
    test_mouse::repeat_utility(&mut app, &ctx, 14);
    assert!(app.controller.z_buffer_views.is_empty());
    assert_eq!(app.controller.workspace.views[&active].mode, mode);
    app.controller.submit("ShowZBuffer").unwrap();
    app.controller.reset_tools().unwrap();
    assert!(app.controller.z_buffer_views.is_empty());
    assert_eq!(app.controller.coordinator().undo_len(), 0);
}
