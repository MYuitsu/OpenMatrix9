// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

impl MatrixApp {
    pub(super) fn surface_edge_view(
        &mut self,
        painter: &egui::Painter,
        camera: &Camera,
        viewport: Viewport,
        response: &egui::Response,
    ) {
        let Some(edit) = self.controller.surface_edge.as_ref() else {
            return;
        };
        if self.controller.validate_context(&edit.context).is_err() {
            return;
        }
        let Ok(projector) = camera.projector(viewport) else {
            return;
        };
        let project = |p| {
            let v = projector.project(p).ok()??;
            Some((egui::pos2(v.screen[0] as f32, v.screen[1] as f32), v.depth))
        };
        let cursor = response.hover_pos().filter(|_| response.hovered());
        let mut best = None;
        let mut rank = (8f32, f64::INFINITY);
        for (i, span) in edit.spans.iter().enumerate() {
            let selected = edit.first == Some(i);
            if !selected && edit.first.is_some() && !edit.merge {
                continue;
            }
            let color = if selected {
                Color32::YELLOW
            } else {
                theme::ACCENT
            };
            for (j, pair) in span.points.windows(2).enumerate() {
                let (Some((a, z)), Some((b, w))) = (project(pair[0]), project(pair[1])) else {
                    continue;
                };
                painter.line_segment([a, b], Stroke::new(1.5, color));
                if j == 0 {
                    painter.circle_filled(a, 3., color);
                }
                if j + 2 == span.points.len() {
                    painter.circle_filled(b, 3., color);
                }
                let Some(p) = cursor else {
                    continue;
                };
                let d = b - a;
                if d.length_sq() < 1e-8 {
                    continue;
                }
                let t = ((p - a).dot(d) / d.length_sq()).clamp(0., 1.);
                let foot = a + t * d;
                let score = (foot.distance(p), z + (w - z) * t as f64);
                if score < rank {
                    rank = score;
                    best = Some((
                        i,
                        (j as f64 + t as f64) / (span.points.len() - 1) as f64,
                        foot,
                    ));
                }
            }
        }
        for &(_, point) in &edit.splits {
            if let Some((p, _)) = project(point) {
                painter.circle_filled(p, 4., Color32::YELLOW);
            }
        }
        if let Some((i, t, foot)) = best {
            painter.circle_stroke(foot, 5., Stroke::new(2., Color32::YELLOW));
            if response.clicked() {
                let result = self.controller.pick_surface_edge(i, t);
                self.feedback(result);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::super::test_mouse::{click, press, utility};
    use super::*;
    use lamynus_core::{
        geometry::{Geometry, Transform},
        model::Entity,
        rhino_semantics as rh, surface_kernel,
    };
    fn sample(hole: bool) -> MatrixApp {
        let mut d = Document::with_template_tolerance("edge");
        let s = surface_kernel::plane(
            [0.; 3],
            [1., 0., 0.],
            [0., 1., 0.],
            12.,
            8.,
            &Limits::default(),
        )
        .unwrap();
        let mut e = Entity::new("surface", Geometry::Surface(s.clone()), d.current_layer);
        e.placement = Transform::translation([-6., -4., 2.]);
        if hole {
            rh::set_trimmed_surface(
                &mut e,
                &rh::TrimmedSurface {
                    underlying: s,
                    outer: vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                    inners: vec![vec![[0.25, 0.25], [0.25, 0.75], [0.75, 0.75], [0.75, 0.25]]],
                    reversed: false,
                },
                &Limits::default(),
            )
            .unwrap();
        }
        d.entities.insert(e.id, e);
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
            .project([x, -4., 2.], vp)
            .unwrap()
            .unwrap();
        egui::pos2(p.screen[0] as f32, p.screen[1] as f32)
    }
    fn trim(app: &MatrixApp) -> rh::TrimmedSurface {
        rh::trimmed_surface_of(
            app.controller.document().entities.values().next().unwrap(),
            &Limits::default(),
        )
        .unwrap()
        .unwrap()
    }
    #[test]
    fn utility_routes_split_and_merge() {
        let mut app = sample(false);
        let ctx = egui::Context::default();
        let split = |app: &mut MatrixApp| {
            for x in [0., 3., -3.] {
                let p = at(app, x);
                click(app, &ctx, p);
            }
            let p = at(app, 0.);
            press(app, &ctx, p, egui::PointerButton::Secondary);
        };
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            4,
            |_| {},
            split,
            |app| {
                let t = trim(app);
                assert_eq!(t.outer.len(), 6);
                for (i, u) in [(1, 0.25), (2, 0.75)] {
                    assert!((t.outer[i][0] - u).abs() < 1e-5);
                }
            },
        );
        test_mouse::repeat_utility(&mut app, &ctx, 4);
        split(&mut app);
        test_mouse::utility_routes(
            &mut app,
            &ctx,
            5,
            |_| {},
            |app| {
                for x in [-4.5, 0.] {
                    let p = at(app, x);
                    click(app, &ctx, p);
                }
            },
            |app| assert_eq!(trim(app).outer.len(), 5),
        );
    }

    #[test]
    fn surface_edge_mouse_splits_then_merges_and_undo_restores_vertices() {
        let mut app = sample(false);
        let ctx = egui::Context::default();
        let old = app.controller.document().entities.clone();
        utility(&mut app, &ctx, 4);
        for x in [0., 3., -3.] {
            let p = at(&app, x);
            click(&mut app, &ctx, p);
        }
        assert_eq!(
            app.controller.surface_edge.as_ref().unwrap().splits.len(),
            2,
            "{}",
            app.transcript.history()
        );
        let p = at(&app, 0.);
        press(&mut app, &ctx, p, egui::PointerButton::Secondary);
        assert_eq!(
            app.controller.coordinator().undo_len(),
            1,
            "{}",
            app.transcript.history()
        );
        let split = trim(&app);
        assert_eq!(split.outer.len(), 6);
        for (i, u) in [(1, 0.25), (2, 0.75)] {
            assert!((split.outer[i][0] - u).abs() < 1e-5);
        }
        assert_eq!(
            app.controller
                .document()
                .entities
                .values()
                .next()
                .unwrap()
                .geometry,
            old.values().next().unwrap().geometry
        );
        utility(&mut app, &ctx, 5);
        for x in [-4.5, 0.] {
            let p = at(&app, x);
            click(&mut app, &ctx, p);
        }
        assert_eq!(trim(&app).outer.len(), 5, "{}", app.transcript.history());
        app.controller.undo().unwrap();
        assert_eq!(trim(&app), split);
        app.controller.undo().unwrap();
        assert_eq!(
            app.controller
                .document()
                .entities
                .values()
                .next()
                .unwrap()
                .extensions,
            old.values().next().unwrap().extensions
        );
        app.controller.redo().unwrap();
        assert_eq!(trim(&app), split);
    }
    #[test]
    fn surface_edge_cmd_inner_loop_show_edges_duplicate_corner_and_cancel() {
        let mut app = sample(true);
        let original = trim(&app);
        let c = &mut app.controller;
        c.submit("MergeEdge").unwrap();
        assert!(c.pick_surface_edge(0, 0.5).is_err());
        c.cancel();
        c.submit("_SplitEdge").unwrap();
        c.pick_surface_edge(4, 0.1).unwrap();
        c.submit("0.5").unwrap();
        assert!(c.submit("0.5").is_err());
        assert!(c.submit("0").is_err());
        c.submit("Cancel").unwrap();
        assert_eq!(c.coordinator().undo_len(), 0);
        c.submit("SplitEdge").unwrap();
        c.pick_surface_edge(4, 0.1).unwrap();
        c.submit("0.5").unwrap();
        c.submit("").unwrap();
        let now = trim(&app);
        assert_eq!(now.outer, original.outer);
        assert_eq!(now.inners[0][1], [0.25, 0.5]);
        let c = &mut app.controller;
        let id = *c.document().entities.keys().next().unwrap();
        c.select_objects(&[id]).unwrap();
        c.submit("ShowEdges").unwrap();
        assert_eq!(c.edge_analysis.as_ref().unwrap().visible().count(), 9);
        c.edge_option("Close").unwrap();
        c.submit("MergeEdge").unwrap();
        c.pick_surface_edge(5, 0.5).unwrap();
        assert!(c.pick_surface_edge(6, 0.5).is_err());
        c.pick_surface_edge(4, 0.5).unwrap();
        assert_eq!(trim(&app), original);
    }
}
