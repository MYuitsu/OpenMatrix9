// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
impl MatrixApp {
    pub(super) fn edge_join_confirming(&self) -> bool {
        self.controller
            .edge_join
            .as_ref()
            .is_some_and(|s| s.tolerance.is_some())
    }
    pub(super) fn edge_join_dialog(&mut self, ctx: &egui::Context) {
        let Some(gap) = self.controller.edge_join.as_ref().and_then(|s| s.tolerance) else {
            return;
        };
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let mut answer = None;
        let modal=theme::modal(ctx,egui::Id::new("edge-joining")).show(ctx,|ui|{
            ui.heading(if vi{"Nối cạnh"}else{"Edge Joining"});
            ui.set_max_width(350.);
            ui.label(if vi{format!("Nối hai cạnh này cần dung sai khoảng {gap:.8} mm. Bạn muốn nối không?")}else{format!("Joining these edges requires an estimated tolerance of {gap:.8} mm. Join these edges?")});
            ui.weak(if vi{"Chỉ áp dụng cho lần nối này."}else{"Applies only to this join."});
            ui.horizontal(|ui|{
                for (label,cmd) in [(if vi{"Có"}else{"Yes"},"Yes"),(if vi{"Không"}else{"No"},"No")]{
                    let b=ui.button(label);
                    #[cfg(test)]
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new(("edge-joining",cmd)),b.rect));
                    if b.clicked(){answer=Some(cmd);}
                }
            });
        });
        if modal.should_close() {
            answer = Some("No");
        }
        if let Some(cmd) = answer {
            let result = self.controller.submit(cmd);
            self.feedback(result);
            self.transcript.set_prompt(&self.live_command_prompt());
            self.focus_cmd = true;
        }
    }
    pub(super) fn edge_join_view(
        &mut self,
        painter: &egui::Painter,
        camera: &Camera,
        viewport: Viewport,
        response: &egui::Response,
    ) {
        let Some(s) = self.controller.edge_join.as_ref() else {
            return;
        };
        if self.controller.validate_context(&s.context).is_err() {
            return;
        }
        let Ok(projector) = camera.projector(viewport) else {
            return;
        };
        let project = |p| {
            let v = projector.project(p).ok()??;
            Some((egui::pos2(v.screen[0] as f32, v.screen[1] as f32), v.depth))
        };
        let cursor = response
            .hover_pos()
            .filter(|_| response.hovered() && s.tolerance.is_none());
        let mut best = None;
        let mut rank = (8f32, true, f64::INFINITY);
        let selected = s
            .picked
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        for (i, edge) in s.edges.iter().enumerate() {
            let chosen = selected.contains(&i);
            let stroke = if chosen {
                Stroke::new(3., Color32::YELLOW)
            } else {
                Stroke::new(1.5, theme::ACCENT)
            };
            for &[p, q] in &edge.lines {
                let (Some((a, z)), Some((b, w))) = (project(p), project(q)) else {
                    continue;
                };
                painter.line_segment([a, b], stroke);
                let Some(c) = cursor else {
                    continue;
                };
                let d = b - a;
                if d.length_sq() < 1e-8 {
                    continue;
                }
                let t = ((c - a).dot(d) / d.length_sq()).clamp(0., 1.);
                let foot = a + d * t;
                // The gap may be smaller than one pointer step. Allow
                // another click at the same pixel to choose the other edge.
                let bias = if chosen && s.picking_second() {
                    1. / painter.ctx().pixels_per_point()
                } else {
                    0.
                };
                let score = (foot.distance(c) + bias, chosen, z + (w - z) * t as f64);
                if score < rank {
                    rank = score;
                    best = Some((i, foot));
                }
            }
        }
        if let Some((index, pos)) = best {
            painter.circle_stroke(pos, 4., Stroke::new(2., Color32::YELLOW));
            if response.clicked() {
                let result = self.controller.pick_join_edge(index);
                self.feedback(result);
                self.transcript.set_prompt(&self.live_command_prompt());
            }
        }
    }
}

#[cfg(all(test, feature = "occt-brep"))]
mod tests {
    use super::super::test_mouse::{click, press, settle, utility};
    use super::*;
    use lamynus_core::{
        geometry::{Geometry, Transform},
        model::Entity,
        surface_kernel,
    };
    fn sample(gap: f64) -> MatrixApp {
        let mut d = Document::with_template_tolerance("joining");
        for x in [-4., gap] {
            let plane = surface_kernel::plane(
                [0.; 3],
                [1., 0., 0.],
                [0., 1., 0.],
                4.,
                6.,
                &Limits::default(),
            )
            .unwrap();
            let mut e = Entity::new("face", Geometry::Surface(plane), d.current_layer);
            e.placement = Transform::translation([x, -3., 2.]);
            d.entities.insert(e.id, e);
        }
        let mut app = MatrixApp::new(d).unwrap();
        app.controller.workspace.active = ViewId::LookingDown;
        app
    }
    fn at(app: &MatrixApp, x: f64) -> Pos2 {
        let id = ViewId::LookingDown;
        let r = app.view_rects[&id];
        let vp = Viewport {
            origin: [r.min.x as f64, r.min.y as f64],
            size: [r.width() as f64, r.height() as f64],
        };
        let p = app.controller.workspace.views[&id]
            .camera
            .project([x, 0., 2.], vp)
            .unwrap()
            .unwrap();
        egui::pos2(p.screen[0] as f32, p.screen[1] as f32)
    }
    fn counts(app: &MatrixApp) -> Vec<(usize, usize, usize)> {
        app.controller
            .document()
            .entities
            .values()
            .map(|e| {
                let Geometry::Brep(b) = &e.geometry else {
                    panic!("{} {}", app.controller.prompt(), app.transcript.history())
                };
                let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
                (m.faces, m.edges, m.naked_edges)
            })
            .collect()
    }
    #[test]
    fn edge_join_mouse_gap_no_yes_does_not_change_model_tolerance() {
        let mut app = sample(0.02);
        let ctx = egui::Context::default();
        let old = app.controller.document().clone();
        for cmd in ["No", "Yes"] {
            utility(&mut app, &ctx, 6);
            let mid = at(&app, 0.01);
            let p = egui::pos2(mid.x.round(), mid.y.round());
            for _ in 0..2 {
                click(&mut app, &ctx, p);
            }
            assert!(
                app.edge_join_confirming(),
                "{} {}",
                app.controller.prompt(),
                app.transcript.history()
            );
            let t = app
                .controller
                .edge_join
                .as_ref()
                .unwrap()
                .tolerance
                .unwrap();
            assert!((t - 0.02).abs() < 1e-6);
            assert!(app.controller.submit("").is_err());
            let p = ctx
                .data(|d| d.get_temp::<Rect>(egui::Id::new(("edge-joining", cmd))))
                .unwrap()
                .center();
            click(&mut app, &ctx, p);
            if cmd == "No" {
                assert_eq!(*app.controller.document(), old);
                assert_eq!(app.controller.coordinator().undo_len(), 0);
            }
        }
        assert_eq!(counts(&app), [(2, 7, 6)]);
        assert_eq!(app.controller.document().tolerance(), old.tolerance());
        app.controller.undo().unwrap();
        assert_eq!(
            app.controller
                .document()
                .entities
                .keys()
                .collect::<Vec<_>>(),
            old.entities.keys().collect::<Vec<_>>()
        );
        app.controller.redo().unwrap();
        assert_eq!(counts(&app), [(2, 7, 6)]);
    }
    #[test]
    fn utility_routes_join_and_unjoin() {
        let mut app = sample(0.);
        let ctx = egui::Context::default();
        let join = |app: &mut MatrixApp| {
            let p = at(app, 0.);
            click(app, &ctx, p);
            click(app, &ctx, p);
        };
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            6,
            |_| {},
            join,
            |app| assert_eq!(counts(app), [(2, 7, 6)]),
        );
        test_mouse::repeat_utility(&mut app, &ctx, 6);
        join(&mut app);
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            7,
            |_| {},
            |app| {
                let p = at(app, 0.);
                click(app, &ctx, p);
                press(app, &ctx, p, egui::PointerButton::Secondary);
            },
            |app| assert_eq!(counts(app), [(1, 4, 4), (1, 4, 4)]),
        );
    }

    #[test]
    fn edge_join_cmd_and_unjoin_menu_share_coincident_pick_and_undo() {
        let mut app = sample(0.);
        let ctx = egui::Context::default();
        settle(&mut app, &ctx);
        app.transcript.set_draft("Join Edges");
        app.submit_draft();
        let p = at(&app, 0.);
        click(&mut app, &ctx, p);
        click(&mut app, &ctx, p);
        assert_eq!(counts(&app), [(2, 7, 6)]);
        utility(&mut app, &ctx, 7);
        let p = at(&app, 0.);
        click(&mut app, &ctx, p);
        assert_eq!(app.controller.edge_join.as_ref().unwrap().picked.len(), 1);
        press(&mut app, &ctx, p, egui::PointerButton::Secondary);
        assert_eq!(
            counts(&app),
            [(1, 4, 4), (1, 4, 4)],
            "{} {}",
            app.controller.prompt(),
            app.transcript.history()
        );
        assert_eq!(app.controller.coordinator().undo_len(), 2);
        app.controller.undo().unwrap();
        assert_eq!(counts(&app), [(2, 7, 6)]);
        app.controller.redo().unwrap();
        assert_eq!(counts(&app), [(1, 4, 4), (1, 4, 4)]);
    }
    #[test]
    fn edge_join_cmd_box_multi_unjoin_toggle_cancel_and_commit() {
        let mut app = MatrixApp::new(Document::with_template_tolerance("box")).unwrap();
        let c = &mut app.controller;
        c.submit("Box 4 6 8").unwrap();
        let undo = c.coordinator().undo_len();
        c.submit("_UnjoinEdge").unwrap();
        c.pick_join_edge(0).unwrap();
        c.pick_join_edge(0).unwrap();
        assert!(c.submit("").is_err());
        c.pick_join_edge(1).unwrap();
        c.submit("Cancel").unwrap();
        assert_eq!(c.coordinator().undo_len(), undo);
        c.submit("UnjoinEdge").unwrap();
        for i in 0..4 {
            c.pick_join_edge(i).unwrap();
        }
        c.submit("").unwrap();
        assert_eq!(c.coordinator().undo_len(), undo + 1);
        let mut m = counts(&app);
        m.sort();
        assert_eq!(m, [(1, 4, 4), (5, 12, 4)]);
        app.controller.undo().unwrap();
        assert_eq!(counts(&app), [(6, 12, 0)]);
    }
}

#[cfg(all(test, feature = "occt-brep"))]
#[test]
fn edge_join_extract_bad_surface_menu_and_cmd_keep_repair_faces() {
    use super::test_mouse::{click, press, utility};
    use lamynus_core::{
        geometry::{Geometry, Transform},
        model::Entity,
        surface_kernel,
    };
    use lamynus_kernel::{creation::measure, editing, measurement};
    let l = Limits::default();
    for from_menu in [false, true] {
        let mut faces = vec![];
        for ([x, y], [u, v]) in [
            ([-3., 0.], [3., 0.]),
            ([3., 0.], [0., 3.]),
            ([0., 3.], [0., -3.]),
        ] {
            let (dx, dy): (f64, f64) = (u - x, v - y);
            let w = dx.hypot(dy);
            let s =
                surface_kernel::plane([x, y, 0.], [dx / w, dy / w, 0.], [0., 0., 1.], w, 3., &l)
                    .unwrap();
            faces.push(measurement::surface_to_face(&s, Transform::identity(), 0.05, &l).unwrap());
        }
        let b = editing::sew_many(&faces, 0.001, 0.05, &l).unwrap();
        let mut fixtures = crate::session::TestBreps::default();
        let mut d = Document::with_template_tolerance("bad surface");
        let mut entity = Entity::new("Panels", fixtures.body(b), d.current_layer);
        let id = entity.id;
        entity.placement = Transform::translation([1., 2., 3.]);
        d.entities.insert(id, entity.clone());
        let mut app =
            MatrixApp::from_controller(fixtures.controller(d, l.clone()).unwrap()).unwrap();
        let ctx = egui::Context::default();
        let c = &mut app.controller;
        c.workspace.active = ViewId::LookingDown;
        c.submit("SelBadObjects").unwrap();
        assert!(c.selected().contains(&id));
        c.submit("Check").unwrap();
        assert!(c.last_measurement().unwrap().contains("1 invalid"));
        if from_menu {
            c.select_objects(&[]).unwrap();
            utility(&mut app, &ctx, 13);
            let r = app.view_rects[&ViewId::LookingDown];
            let vp = Viewport {
                origin: [r.min.x as f64, r.min.y as f64],
                size: [r.width() as f64, r.height() as f64],
            };
            let p = app.controller.workspace.views[&ViewId::LookingDown]
                .camera
                .project([-1., 2., 6.], vp)
                .unwrap()
                .unwrap();
            let p = egui::pos2(p.screen[0] as f32, p.screen[1] as f32);
            click(&mut app, &ctx, p);
            assert!(
                app.controller.selected().contains(&id),
                "{}",
                app.transcript.history()
            );
            press(&mut app, &ctx, p, egui::PointerButton::Secondary);
        } else {
            c.submit("_ExtractBadSrf").unwrap();
        }
        let c = &mut app.controller;
        assert_eq!(
            c.document().entities.len(),
            3,
            "{} {}",
            c.prompt(),
            app.transcript.history()
        );
        assert_eq!(c.selected().len(), 2);
        for e in c.document().entities.values() {
            let Geometry::Brep(b) = &e.geometry else {
                panic!()
            };
            assert_eq!(e.placement, entity.placement);
            assert_eq!(measure(b, &l).unwrap().faces, 1);
            if e.id != id {
                assert!(c.selected().contains(&e.id));
                assert!(e.label.contains("self-intersection"));
                assert!((measure(b, &l).unwrap().area_mm2 - 18.).abs() < 1e-7);
            }
        }
        c.undo().unwrap();
        assert_eq!(c.document().entities.len(), 1);
        assert_eq!(c.document().entities[&id].geometry, entity.geometry);
        c.redo().unwrap();
        assert_eq!(c.document().entities.len(), 3);
        if from_menu {
            c.undo().unwrap();
            c.select_objects(&[id]).unwrap();
            test_mouse::repeat_utility(&mut app, &ctx, 13);
            let c = &app.controller;
            assert_eq!(c.document().entities.len(), 3);
            for e in c.document().entities.values().filter(|e| e.id != id) {
                let Geometry::Brep(b) = &e.geometry else {
                    panic!()
                };
                assert!((measure(b, &l).unwrap().area_mm2 - 18.).abs() < 1e-7);
            }
        }
    }
}
#[cfg(all(test, feature = "occt-brep"))]
#[test]
fn edge_join_extract_bad_surface_clean_box_and_cancel_do_not_edit() {
    let mut app = MatrixApp::new(Document::with_template_tolerance("healthy box")).unwrap();
    let c = &mut app.controller;
    c.submit("Box 2 4 6").unwrap();
    let id = *c.document().entities.keys().next().unwrap();
    let before = c.document().clone();
    let undo = c.coordinator().undo_len();
    c.select_objects(&[]).unwrap();
    c.submit("ExtractBadSrf").unwrap();
    c.submit("Cancel").unwrap();
    c.select_objects(&[id]).unwrap();
    c.submit("ExtractBadSrf").unwrap();
    assert_eq!(c.last_measurement(), Some("No bad surfaces found"));
    assert_eq!(c.coordinator().undo_len(), undo);
    assert_eq!(c.document(), &before);
}
