// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
    use lamynus_core::{
        geometry::{Geometry, Mesh},
        model::Entity,
    };

    #[test]
    fn extract_render_mesh_menu_page_two_and_cmd_preserve_display_and_placement() {
        use lamynus_core::{budget::Limits, geometry::Transform, surface_kernel};
        use lamynus_scene::scene::RenderBuffers;
        let mut doc = Document::with_template_tolerance("display mesh");
        let s = surface_kernel::plane(
            [0.; 3],
            [1., 0., 0.],
            [0., 1., 0.],
            10.,
            10.,
            &Limits::default(),
        )
        .unwrap();
        let mut e = Entity::new("plane", Geometry::Surface(s), doc.current_layer);
        e.placement = Transform::translation([10., 20., 30.]);
        let id = e.id;
        doc.entities.insert(id, e.clone());
        let mut app = MatrixApp::new(doc).unwrap();
        let buf = app
            .controller
            .scene()
            .unwrap()
            .objects
            .iter()
            .find(|o| o.root == id)
            .unwrap()
            .buffers
            .clone();
        let RenderBuffers::Mesh {
            vertices,
            triangles,
            ..
        } = buf.as_ref()
        else {
            panic!()
        };
        assert!(!triangles.is_empty());
        let ctx = egui::Context::default();
        for route in ["CMD", "Menu", "History"] {
            if route == "Menu" {
                app.controller.select_objects(&[id]).unwrap();
                test_mouse::utility(&mut app, &ctx, 21);
            } else if route == "History" {
                app.controller.select_objects(&[id]).unwrap();
                test_mouse::repeat_utility(&mut app, &ctx, 21);
            } else {
                app.controller.select_objects(&[]).unwrap();
                app.controller.submit("ExtractRenderMesh").unwrap();
                app.controller.select_objects(&[id]).unwrap();
                app.controller.submit("").unwrap();
            }
            let ents = &app.controller.document().entities;
            assert_eq!(ents.len(), 2);
            assert_eq!(ents[&id], e);
            let added = ents.values().find(|x| x.id != id).unwrap();
            assert_eq!(added.placement, e.placement);
            let Geometry::Mesh(mesh) = &added.geometry else {
                panic!()
            };
            assert_eq!(&mesh.vertices, vertices);
            assert!(
                mesh.faces
                    .iter()
                    .map(Vec::as_slice)
                    .eq(triangles.iter().map(|t| t.0.as_slice()))
            );
            assert_eq!(app.controller.coordinator().undo_len(), 1);
            app.controller.undo().unwrap();
            assert_eq!(app.controller.document().entities.len(), 1);
            app.controller.redo().unwrap();
            assert_eq!(app.controller.document().entities.len(), 2);
            app.controller.undo().unwrap();
        }
    }

    #[test]
    fn edge_analysis_menu_filters_mesh_opens_zoom_and_marks_once() {
        let mut doc = Document::with_template_tolerance("edge analysis");
        let mesh = Mesh {
            vertices: vec![
                [0.; 3],
                [4., 0., 0.],
                [0., 2., 0.],
                [0., -2., 0.],
                [0., 0., 2.],
            ],
            faces: vec![vec![0, 1, 2], vec![1, 0, 3], vec![0, 1, 4]],
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        };
        let mut object = Entity::new("fan", Geometry::Mesh(mesh), doc.current_layer);
        let id = object.id;
        object.placement = lamynus_core::geometry::Transform::translation([10., 20., 30.]);
        doc.entities.insert(id, object);
        let mut app = MatrixApp::new(doc).unwrap();
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280., 900.))),
                    focused: true,
                    events,
                    ..Default::default()
                },
                |ui| app.show(ui),
            )
            .textures_delta
            .clear();
        };
        let click = |app: &mut MatrixApp, pos| {
            frame(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                frame(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
            for _ in 0..4 {
                frame(app, vec![]);
            }
        };
        let count = |app: &MatrixApp| {
            app.controller
                .edge_analysis
                .as_ref()
                .unwrap()
                .visible()
                .count()
        };
        app.controller.select_objects(&[id]).unwrap();
        for _ in 0..4 {
            frame(&mut app, vec![]);
        }
        let tab = app.top_menu_rect(2).unwrap().center();
        click(&mut app, tab);
        let at = app.rail_icon_rects[2 + 3].center();
        click(&mut app, at);
        assert_eq!(count(&app), 7);
        app.controller.edge_option("Close").unwrap();
        let recent = app.controller.recent();
        assert_eq!(recent.back().unwrap(), "AnalyzeEdgeToolsShowEdges");
        let pos = app.rail_icon_rects[recent.len() - 1].center();
        click(&mut app, pos);
        assert_eq!(count(&app), 7);
        let radio = |key: &str| {
            ctx.data(|d| d.get_temp::<Rect>(egui::Id::new(("edge-analysis", key))))
                .unwrap()
                .center()
        };
        click(&mut app, radio("Naked"));
        assert_eq!(count(&app), 6);
        click(&mut app, radio("NonManifold"));
        assert_eq!(count(&app), 1);
        app.controller.submit("ShowEdges Current").unwrap();
        assert_eq!(app.controller.coordinator().undo_len(), 0);
        app.controller.submit("ShowEdges Mark").unwrap();
        assert!(
            app.controller
                .document()
                .entities
                .values()
                .any(|e| matches!(e.geometry, Geometry::Point([10., 20., 30.])))
        );
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("ShowEdges").unwrap();
        app.controller.submit("ShowEdges Naked").unwrap();
        assert_eq!(count(&app), 6);
        app.controller.submit("ShowEdges Close").unwrap();
        assert!(app.controller.edge_analysis.is_none());
    }
    #[cfg(feature = "occt-brep")]
    #[test]
    fn edge_analysis_box_has_twelve_edges_and_no_open_edges() {
        let mut app =
            MatrixApp::new(Document::with_template_tolerance("edge analysis BRep")).unwrap();
        app.controller.submit("Box 4 6 8").unwrap();
        let id = *app.controller.document().entities.keys().next().unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.submit("ShowEdges").unwrap();
        assert_eq!(
            app.controller
                .edge_analysis
                .as_ref()
                .unwrap()
                .visible()
                .count(),
            12
        );
        app.controller.submit("ShowEdges Naked").unwrap();
        assert_eq!(
            app.controller
                .edge_analysis
                .as_ref()
                .unwrap()
                .visible()
                .count(),
            0
        );
        app.controller.submit("ShowEdges NonManifold").unwrap();
        assert_eq!(
            app.controller
                .edge_analysis
                .as_ref()
                .unwrap()
                .visible()
                .count(),
            0
        );
    }
}

impl MatrixApp {
    pub(super) fn edge_analysis_ui(&mut self, ctx: &egui::Context) {
        let Some(state) = self.controller.edge_analysis.as_ref() else {
            return;
        };
        if self.controller.validate_context(&state.context).is_err() {
            self.controller.edge_analysis = None;
            return;
        }
        let enabled = !self.controller.is_running()
            && self.controller.addon_session().is_none()
            && self.controller.file_operation().is_none();
        let state = self.controller.edge_analysis.as_mut().unwrap();
        let mut action = None;
        let mut open = true;
        theme::editor_window(ctx, "show-edges", "Edge Analysis")
            .open(&mut open)
            .default_pos(egui::pos2(340., 160.))
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    for (key, label) in [
                        ("AllEdges", "All edges"),
                        ("Naked", "Naked edges"),
                        ("NonManifold", "Non-manifold edges"),
                    ] {
                        let response = ui.radio(state.mode == key, label);
                        #[cfg(test)]
                        ctx.data_mut(|d| {
                            d.insert_temp(egui::Id::new(("edge-analysis", key)), response.rect)
                        });
                        if response.clicked() {
                            action = Some(key);
                        }
                    }
                    let n = state.visible().count();
                    ui.horizontal(|ui| {
                        ui.color_edit_button_srgb(&mut state.rgb);
                        ui.label(format!("{n} edges"));
                    });
                    ui.horizontal(|ui| {
                        for (key, label) in [("Add", "Add objects"), ("Remove", "Remove objects")] {
                            if ui
                                .button(label)
                                .on_hover_text("Select objects in a viewport first")
                                .clicked()
                            {
                                action = Some(key);
                            }
                        }
                    });
                    ui.add_enabled_ui(n > 0, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Zoom");
                            for key in ["All", "Current", "Previous", "Next"] {
                                if ui.button(key).clicked() {
                                    action = Some(key);
                                }
                            }
                        });
                        if ui.button("Mark").clicked() {
                            action = Some("Mark");
                        }
                    });
                });
            });
        if !open {
            action = Some("Close");
        }
        if let Some(key) = action {
            let result = self.controller.edge_option(key);
            self.feedback(result);
        }
    }

    pub(super) fn paint_edge_analysis(
        &self,
        painter: &egui::Painter,
        view: &lamynus_scene::workspace::ViewState,
        viewport: Viewport,
    ) {
        let Some(state) = self.controller.edge_analysis.as_ref() else {
            return;
        };
        if self.controller.validate_context(&state.context).is_err() {
            return;
        }
        let [r, g, b] = state.rgb;
        let color = Color32::from_rgb(r, g, b);
        let project = |p| {
            view.camera
                .project(p, viewport)
                .ok()
                .flatten()
                .map(|v| egui::pos2(v.screen[0] as f32, v.screen[1] as f32))
        };
        for edge in state.visible() {
            for &[a, b] in &edge.lines {
                if let (Some(a), Some(b)) = (project(a), project(b)) {
                    painter.line_segment([a, b], egui::Stroke::new(2., color));
                }
            }
            for p in [edge.lines[0][0], edge.lines.last().unwrap()[1]] {
                if let Some(at) = project(p) {
                    painter.circle_filled(at, 3., color);
                }
            }
        }
    }
}
