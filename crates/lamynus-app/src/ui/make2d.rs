// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::session::make2d::LABELS;
use lamynus_scene::make2d::Layout;

impl MatrixApp {
    pub(super) fn make2d_ui(&mut self, ctx: &egui::Context) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let tr = |en: &'static str, local: &'static str| if vi { local } else { en };
        let layers = self
            .controller
            .document()
            .layers
            .values()
            .map(|l| (l.name.clone(), l.color))
            .collect::<Vec<_>>();
        let Some(d) = self.controller.drawing_options.as_mut() else {
            return;
        };
        if let Some(r) = self.view_rects.get(&d.context.view) {
            d.options.aspect = f64::from(r.aspect_ratio());
        }
        let mut command = None;
        let modal = theme::modal(ctx, egui::Id::new("make2d")).show(ctx, |ui| {
            let remember = |_key: &str, r: egui::Response| {
                #[cfg(test)]
                ctx.data_mut(|m| m.insert_temp(egui::Id::new(("make2d", _key)), r.rect));
                r.clicked()
            };
            ui.heading(tr("Make 2D Drawing", "Tạo bản vẽ 2D"));
            ui.weak(tr(
                "Approximate curves from the current display geometry",
                "Tạo đường gần đúng theo hình học đang hiển thị",
            ));
            ui.separator();
            for (key, label, layout) in [
                (
                    "view",
                    tr("Current View", "Góc nhìn hiện tại"),
                    Layout::View,
                ),
                (
                    "plane",
                    tr("Current CPlane", "Mặt phẳng dựng hiện tại"),
                    Layout::Plane,
                ),
                ("usa", tr("4-View (USA)", "4 hình chiếu (Mỹ)"), Layout::Us),
                (
                    "europe",
                    tr("4-View (Europe)", "4 hình chiếu (Châu Âu)"),
                    Layout::Europe,
                ),
            ] {
                remember(key, ui.radio_value(&mut d.options.layout, layout, label));
            }
            ui.separator();
            remember(
                "tangent",
                ui.checkbox(
                    &mut d.options.tangents,
                    tr("Show tangent edges", "Hiện cạnh tiếp tuyến"),
                ),
            );
            remember(
                "hidden",
                ui.checkbox(
                    &mut d.options.hidden,
                    tr("Create hidden lines", "Tạo nét khuất"),
                ),
            );
            remember(
                "rectangle",
                ui.checkbox(
                    &mut d.options.rectangle,
                    tr("Show viewport rectangle", "Vẽ khung hình chiếu"),
                ),
            );
            remember(
                "maintain",
                ui.checkbox(
                    &mut d.maintain,
                    tr("Maintain source layers", "Giữ màu lớp nguồn"),
                ),
            );
            if !d.maintain {
                egui::Grid::new("make2d-layers").show(ui, |ui| {
                    for (i, name) in d.layers.iter_mut().enumerate() {
                        if (i >= 2 && !d.options.hidden) || (i % 2 == 1 && !d.options.tangents) {
                            continue;
                        }
                        ui.label(tr(
                            LABELS[i],
                            [
                                "Nét thấy",
                                "Tiếp tuyến thấy",
                                "Nét khuất",
                                "Tiếp tuyến khuất",
                            ][i],
                        ));
                        ui.add(
                            egui::TextEdit::singleline(name)
                                .desired_width(148.)
                                .char_limit(120),
                        );
                        egui::ComboBox::from_id_salt(("drawing-layer", i))
                            .width(48.)
                            .selected_text(tr("Layer", "Lớp"))
                            .show_ui(ui, |ui| {
                                for (label, [r, g, b, _]) in &layers {
                                    if ui
                                        .selectable_label(
                                            name == label,
                                            egui::RichText::new(label)
                                                .color(Color32::from_rgb(*r, *g, *b)),
                                        )
                                        .clicked()
                                    {
                                        *name = label.clone();
                                    }
                                }
                            });
                        ui.end_row();
                    }
                });
                if ui
                    .button(tr("Restore Defaults", "Khôi phục mặc định"))
                    .clicked()
                {
                    d.layers = LABELS.map(String::from);
                }
            }
            if let Some(err) = &d.error {
                ui.colored_label(ui.visuals().error_fg_color, err);
            }
            ui.separator();
            ui.horizontal(|ui| {
                if remember("ok", ui.add(theme::apply_button("OK"))) {
                    command = Some("OK");
                }
                if remember("cancel", ui.button(tr("Cancel", "Hủy"))) {
                    command = Some("Cancel");
                }
            });
        });
        if modal.should_close() {
            command = Some("Cancel");
        }
        if let Some(cmd) = command {
            let result = self.controller.submit(cmd);
            if let Err(err) = &result
                && let Some(d) = self.controller.drawing_options.as_mut()
            {
                d.error = Some(err.to_string());
            }
            self.feedback(result);
            self.focus_cmd = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_mouse::{click, press, utility};
    use super::*;
    use lamynus_core::{
        geometry::{Curve, Geometry, Mesh, Transform},
        model::{Entity, Layer},
        surface_kernel,
    };
    use lamynus_scene::camera::CPlane;

    fn sample() -> MatrixApp {
        let mut d = Document::with_template_tolerance("drawing");
        let l = Layer::new("Band", [60, 180, 160, 255]);
        let layer = Some(l.id);
        d.layer_order.push(l.id);
        d.layers.insert(l.id, l);
        let s = surface_kernel::plane(
            [0.; 3],
            [1., 0., 0.],
            [0., 1., 0.],
            4.,
            4.,
            &Limits::default(),
        )
        .unwrap();
        let mut e = Entity::new("front", Geometry::Surface(s), layer);
        e.placement = Transform::translation([0., 0., 2.]);
        d.entities.insert(e.id, e);
        let wire = Entity::new(
            "back",
            Geometry::Curve(Curve::Line {
                start: [-2., 1.125, 0.],
                end: [6., 1.125, 0.],
                domain: [0., 1.],
            }),
            layer,
        );
        d.entities.insert(wire.id, wire);
        let mut app = MatrixApp::new(d).unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app
    }
    fn select(app: &mut MatrixApp) {
        let ids: Vec<_> = app.controller.document().entities.keys().copied().collect();
        app.controller.select_objects(&ids).unwrap();
    }
    #[test]
    fn make2d_mouse_dialog_select_both_hidden_lines_plane_cancel_undo_redo() {
        let mut app = sample();
        let ctx = egui::Context::default();
        let before = app.controller.document().clone();
        let hit = |app: &mut MatrixApp, key: &str| {
            let pos = ctx
                .data(|d| d.get_temp::<Rect>(egui::Id::new(("make2d", key))))
                .unwrap_or_else(|| panic!("{key} {}", app.transcript.history()))
                .center();
            click(app, &ctx, pos);
        };
        utility(&mut app, &ctx, 8);
        let r = app.view_rects[&ViewId::LookingDown];
        let vp = Viewport {
            origin: [r.min.x as f64, r.min.y as f64],
            size: [r.width() as f64, r.height() as f64],
        };
        for p in [[2., 4., 2.], [-1.5, 1.125, 0.]] {
            let pos = app.controller.workspace.views[&ViewId::LookingDown]
                .camera
                .project(p, vp)
                .unwrap()
                .unwrap()
                .screen;
            click(&mut app, &ctx, egui::pos2(pos[0] as f32, pos[1] as f32));
        }
        assert_eq!(
            app.controller.selected().len(),
            2,
            "{}",
            app.transcript.history()
        );
        press(&mut app, &ctx, r.center(), egui::PointerButton::Secondary);
        hit(&mut app, "plane");
        hit(&mut app, "hidden");
        assert_eq!(app.controller.document().entities, before.entities);
        hit(&mut app, "cancel");
        assert_eq!(app.controller.document().layers, before.layers);
        assert_eq!(app.controller.coordinator().undo_len(), 0);
        select(&mut app);
        utility(&mut app, &ctx, 8);
        hit(&mut app, "plane");
        hit(&mut app, "hidden");
        hit(&mut app, "ok");
        assert_eq!(
            app.controller.coordinator().undo_len(),
            1,
            "{} {:?}",
            app.transcript.history(),
            app.controller
                .drawing_options
                .as_ref()
                .and_then(|d| d.error.clone())
        );
        let after = app.controller.document();
        let mut sections = vec![];
        for e in after
            .entities
            .values()
            .filter(|e| !before.entities.contains_key(&e.id))
        {
            let Geometry::Curve(Curve::Line { start, end, .. }) = &e.geometry else {
                panic!()
            };
            assert_eq!([start[2], end[2]], [0., 0.]);
            if (start[1] - 1.125).abs() < 1e-8 && (end[1] - 1.125).abs() < 1e-8 {
                let name = after.layers[&e.attributes.layer.unwrap()].name.as_str();
                sections.push((
                    start[0].round() as i32,
                    end[0].round() as i32,
                    name == "Hidden Lines",
                ));
            }
        }
        sections.sort();
        assert_eq!(sections, [(-2, 0, false), (0, 4, true), (4, 6, false)]);
        let n = after.entities.len();
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities, before.entities);
        assert_eq!(app.controller.document().layers, before.layers);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document().entities.len(), n);
    }

    #[test]
    fn make2d_cmd_four_view_layouts_mirror_sheet_and_keep_layer_color() {
        let mut results = vec![];
        for layout in ["USA", "Europe"] {
            let mut app = sample();
            select(&mut app);
            for input in ["Make2D", layout, "MaintainSourceLayers", "Rectangle", "OK"] {
                app.controller.submit(input).unwrap();
            }
            let doc = app.controller.document();
            let layer = doc
                .layers
                .values()
                .find(|l| l.name == "Band Visible")
                .unwrap();
            assert_eq!(layer.color, [60, 180, 160, 255]);
            let mut range = [f64::INFINITY, f64::NEG_INFINITY];
            let mut count = 0;
            for e in doc
                .entities
                .values()
                .filter(|e| e.attributes.layer == Some(layer.id))
            {
                let Geometry::Curve(Curve::Line { start, end, .. }) = &e.geometry else {
                    panic!()
                };
                for p in [start, end] {
                    range[0] = range[0].min(p[0]);
                    range[1] = range[1].max(p[0]);
                }
                count += 1;
            }
            assert!(count > 16);
            results.push((range, count));
        }
        assert_eq!(results[0].1, results[1].1);
        assert!(results[0].0[1] > -results[0].0[0]);
        assert!((results[0].0[1] + results[1].0[0]).abs() < 1e-8);
    }
    #[test]
    #[cfg(feature = "occt-brep")]
    fn make2d_cmd_current_view_box_keeps_outline_without_face_diagonals() {
        let mut app = MatrixApp::new(Document::with_template_tolerance("box")).unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app.controller.submit("Box 4 6 8").unwrap();
        let source = app
            .controller
            .document()
            .entities
            .values()
            .next()
            .unwrap()
            .clone();
        let ctx = egui::Context::default();
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            8,
            select,
            |app| {
                app.controller.submit("CurrentView").unwrap();
                app.controller.submit("").unwrap();
            },
            |app| {
                let doc = app.controller.document();
                let mut total = 0.;
                let mut count = 0;
                for entity in doc.entities.values().filter(|e| e.id != source.id) {
                    let Geometry::Curve(Curve::Line { start, end, .. }) = entity.geometry else {
                        panic!()
                    };
                    let dx = (end[0] - start[0]).abs();
                    let dy = (end[1] - start[1]).abs();
                    assert!(dx.min(dy) < 1e-7);
                    total += dx + dy;
                    count += 1;
                }
                assert!(count >= 4);
                assert!(
                    (total - 20.).abs() < 1e-5,
                    "perimeter {total} in {count} segments"
                );
                assert_eq!(doc.entities[&source.id], source);
            },
        );
    }
    #[test]
    fn make2d_cmd_offset_plane_and_refuse_mesh() {
        let mut app = sample();
        select(&mut app);
        let before = app.controller.document().clone();
        app.controller
            .workspace
            .views
            .get_mut(&ViewId::LookingDown)
            .unwrap()
            .cplane = CPlane::world_xy().with_origin([0., 0., 7.]).unwrap();
        for cmd in ["Make2D", "CurrentCPlane", "OK"] {
            app.controller.submit(cmd).unwrap();
        }
        let out: Vec<_> = app
            .controller
            .document()
            .entities
            .values()
            .filter(|e| !before.entities.contains_key(&e.id))
            .collect();
        assert!(!out.is_empty());
        for e in out {
            let Geometry::Curve(Curve::Line { start, end, .. }) = &e.geometry else {
                panic!()
            };
            assert_eq!([start[2], end[2]], [7.; 2]);
        }
        let mut d = Document::with_template_tolerance("unsupported mesh");
        let mesh = Entity::new(
            "mesh",
            Geometry::Mesh(Mesh {
                vertices: vec![[0.; 3], [1., 0., 0.], [0., 1., 0.]],
                faces: vec![vec![0, 1, 2]],
                normals: vec![],
                colors: vec![],
                corner_uvs: vec![],
            }),
            d.current_layer,
        );
        d.entities.insert(mesh.id, mesh);
        let mut app = MatrixApp::new(d).unwrap();
        select(&mut app);
        assert!(app.controller.submit("Make2D").is_err());
        assert!(app.controller.drawing_options.is_none());
        assert_eq!(app.controller.coordinator().undo_len(), 0);
    }
}
