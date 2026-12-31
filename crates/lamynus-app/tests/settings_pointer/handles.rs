// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use eframe::egui::{self, Event, Id, Pos2, Vec2};
use lamynus_app::{
    session::{head_commands::HeadDraft, settings_commands::SettingsDraft},
    ui::MatrixApp,
};
use lamynus_scene::{camera::Camera, workspace::ViewId};

struct Pointer {
    app: MatrixApp,
    ctx: egui::Context,
    view: ViewId,
}

impl Pointer {
    fn new(controller: Controller, height: f64) -> Self {
        let mut app = MatrixApp::new(controller.document().clone()).unwrap();
        app.controller = controller;
        let view = ViewId::LookingDown;
        app.controller.workspace.toggle_maximize(view).unwrap();
        app.controller.workspace.active = view;
        app.controller
            .workspace
            .views
            .get_mut(&view)
            .unwrap()
            .camera =
            Camera::orthographic([8., -22., 16.], [1., 0., 0.], [0., 0., 1.], height).unwrap();
        let mut p = Self {
            app,
            ctx: egui::Context::default(),
            view,
        };
        p.refresh();
        p
    }
    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        let mut out = self.ctx.run_ui(
            egui::RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(1600., 1000.),
                )),
                ..Default::default()
            },
            |ui| self.app.show(ui),
        );
        out.textures_delta.clear();
        out
    }
    fn refresh(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }
    fn button(&mut self, pos: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        }]);
    }
    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, true);
        self.button(pos, false);
    }
    fn drag_id(&mut self, id: Id, delta: Vec2) {
        let r = self.ctx.read_response(id).expect("visible handle");
        let pos = r.rect.center();
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, true);
        self.frame(vec![Event::PointerMoved(pos + delta)]);
        self.button(pos + delta, false);
        self.refresh();
    }
    fn drag(&mut self, key: &str, delta: Vec2) {
        self.drag_id(Id::new(("setting arrow", self.view as u8, key)), delta);
    }
    fn cmd(&mut self, s: &str) {
        self.app.controller.submit(s).unwrap();
        self.refresh();
    }
    fn project(&self, p: [f64; 3]) -> Pos2 {
        let r = self.app.view_rects[&self.view];
        let vp = lamynus_scene::camera::Viewport {
            origin: [r.left() as f64, r.top() as f64],
            size: [r.width() as f64, r.height() as f64],
        };
        let s = self.app.controller.workspace.views[&self.view]
            .camera
            .project(p, vp)
            .unwrap()
            .unwrap()
            .screen;
        Pos2::new(s[0] as f32, s[1] as f32)
    }
    fn pick(&mut self, key: &str) {
        let pos = self
            .ctx
            .read_response(Id::new(("setting pick", self.view as u8, key)))
            .expect("component letter")
            .rect
            .center();
        self.click(pos);
        self.refresh();
    }
    fn label(&mut self, name: &str) -> Option<Pos2> {
        self.frame(vec![]).shapes.into_iter().find_map(|clipped| {
            if let egui::Shape::Text(t) = clipped.shape
                && t.galley.text() == name
            {
                let pos = t.pos + t.galley.size() * 0.5;
                if clipped.clip_rect.contains(pos) {
                    return Some(pos);
                }
            }
            None
        })
    }
}

fn viewport_test(run: fn()) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn three_channel_offsets_drag_preview_and_commit_once() {
    viewport_test(|| {
        let mut p = Pointer::new(
            gem_controller(&[[-3., 0., 0.], [0., 0., 0.], [3., 0., 0.]]),
            14.,
        );
        let before = p.app.controller.document().entities.clone();
        p.cmd("gvChannelBorder");
        for key in ["offset", "endoffset", "voffset"] {
            let read = |p: &Pointer| {
                let SettingsDraft::Border { params, border, .. } =
                    &p.app.controller.settings_pending().unwrap().draft
                else {
                    panic!()
                };
                (
                    match key {
                        "offset" => params.side_offset_mm,
                        "endoffset" => params.end_offset_mm,
                        _ => params.v_offset_mm,
                    },
                    border.left_points.clone(),
                )
            };
            let a = read(&p);
            p.drag(key, egui::vec2(13., -12.));
            let b = read(&p);
            assert_ne!(a.0, b.0, "{key} drag");
            assert_ne!(a.1, b.1, "{key} geometry");
        }
        assert_eq!(p.app.controller.document().entities, before);
        p.cmd("Enter");
        assert_eq!(p.app.controller.document().entities.len(), before.len() + 2);
        p.app.controller.undo().unwrap();
        assert_eq!(p.app.controller.document().entities, before);
    });
}

#[test]
fn head_letters_select_independent_prong_ends_and_rails() {
    viewport_test(|| {
        let (mut doc, _) = gem_document(&[[0.; 3]]);
        let gem = gem_entity("Head stone", &GemSpec::round(6., 3.72).unwrap(), None).unwrap();
        let id = gem.id;
        doc.entities.clear();
        doc.entities.insert(id, gem);
        let mut c = Controller::new(doc, Default::default()).unwrap();
        c.select_objects(&[id]).unwrap();
        let mut p = Pointer::new(c, 12.);
        p.cmd("gvHeadBuilder");
        p.cmd("Level=4");
        let meshes = |p: &Pointer| {
            let HeadDraft::Head { setting, .. } = &p.app.controller.head_pending().unwrap().draft
            else {
                panic!()
            };
            (
                setting
                    .prongs
                    .iter()
                    .map(|s| s.mesh.clone())
                    .collect::<Vec<_>>(),
                setting.rails.clone(),
            )
        };
        let original = meshes(&p);
        p.pick("prongbase=2");
        p.drag("endx", egui::vec2(10., -9.));
        let changed = meshes(&p);
        assert_ne!(changed.0[1], original.0[1]);
        assert_eq!(changed.0[0], original.0[0]);
        assert_eq!(changed.1, original.1);
        p.pick("rail=1");
        p.drag("selectedraily", egui::vec2(0., -11.));
        let result = meshes(&p);
        assert_ne!(result.1[0], original.1[0]);
        assert_eq!(result.1[1], original.1[1]);
        assert_eq!(result.0, changed.0);
        p.cmd("Cancel");
        assert_eq!(p.app.controller.document().entities.len(), 1);
    });
}

#[test]
fn bezel_and_dimensional_cutter_drags_change_separate_previews() {
    viewport_test(|| {
        let mut p = Pointer::new(gem_controller(&[[0.; 3]]), 22.);
        p.cmd("gvBezelBuilder");
        let read = |p: &Pointer| {
            let HeadDraft::Bezel { params, bezel, .. } =
                &p.app.controller.head_pending().unwrap().draft
            else {
                panic!()
            };
            (params.height_mm, bezel.mesh.clone())
        };
        let before = read(&p);
        p.drag("height", egui::vec2(0., 10.));
        let after = read(&p);
        assert_ne!(before.0, after.0);
        assert_ne!(before.1, after.1);
        p.cmd("Cancel");
        p.cmd("gvBezelCutter");
        p.cmd("Dims=on");
        for key in [
            "xinside",
            "xoutside",
            "yinside",
            "youtside",
            "cutterlength",
            "cutterangle",
            "xoffset",
            "yoffset",
            "zoffset",
        ] {
            let snapshot = |p: &Pointer| {
                let HeadDraft::Scallop {
                    params, scallop, ..
                } = &p.app.controller.head_pending().unwrap().draft
                else {
                    panic!()
                };
                (
                    params.dims.clone(),
                    scallop.as_ref().unwrap().cutters[0].clone(),
                )
            };
            let before = snapshot(&p);
            p.drag(key, egui::vec2(7., -7.));
            let after = snapshot(&p);
            assert_ne!(before.0, after.0, "{key} input");
            assert_ne!(before.1, after.1, "{key} geometry");
        }
    });
}

#[test]
fn metal_end_and_profile_drags_respect_mirror_and_level() {
    viewport_test(|| {
        let mut p = Pointer::new(
            gem_controller(&[[-3., 0., 0.], [0., 0., 0.], [3., 0., 0.]]),
            12.,
        );
        p.cmd("gvMetalPiece");

        let body = |p: &Pointer| {
            let SettingsDraft::Metal { piece, .. } =
                &p.app.controller.settings_pending().unwrap().draft
            else {
                panic!()
            };
            piece.bodies[0].vertices.clone()
        };
        let menu = p.label("Top Profile").expect("top profile picker");
        p.click(menu);
        p.refresh();
        let shape = p.label("Round").expect("round profile choice");
        p.click(shape);
        p.refresh();
        let count = body(&p).len();
        let menu = p.label("Top Profile").unwrap();
        p.click(menu);
        p.refresh();
        let flat = p.label("Flat").unwrap();
        p.click(flat);
        p.refresh();
        assert!(
            count > body(&p).len(),
            "the cap must change the cross section"
        );
        let at = p.label("Level · Dimensions").unwrap();
        p.click(at);
        p.refresh();
        let before = body(&p);
        p.drag("profileoffset", egui::vec2(0., 12.));
        assert!(body(&p) != before);
        p.cmd("level=1");
        let before = body(&p);
        p.drag("profile.2.1", egui::vec2(0., -15.));
        let after = body(&p);
        assert_ne!(before[2], after[2]);
        assert_eq!(before[0], after[0]);
        p.cmd("mirror=off");
        p.cmd("level=7");
        let before = body(&p);
        p.drag("end.1.0.2.1", egui::vec2(0., -15.));
        let after = body(&p);
        assert_eq!(before[..4], after[..4]);
        assert_ne!(before[10], after[10]);
        p.cmd("Enter");
        p.app.controller.undo().unwrap();
        assert!(labels(&p.app.controller, "Metal Piece").is_empty());
    });
}

#[test]
fn bead_curve_picks_gem_and_commits_the_preview_positions() {
    viewport_test(|| {
        let (mut doc, ids) = gem_document(&[[0., 4., 0.]]);
        let curve = lamynus_core::model::Entity::new("Guide", Geometry::Curve(line_curve(8.)), None);
        let id = curve.id;
        doc.entities.insert(id, curve);
        let mut c = Controller::new(doc, Default::default()).unwrap();
        c.select_objects(&[id]).unwrap();
        let mut p = Pointer::new(c, 16.);
        p.cmd("gvBeadOnCrv");
        p.cmd("Direction=Down");
        p.cmd("Count=5");
        p.cmd("Taper=on");
        p.cmd("ObjectType=SelectGem");
        p.click(p.project([0., 4., 0.]));
        p.refresh();
        assert!(!p.app.controller.bead_model_needs_pick());
        let snapshot = |p: &Pointer| {
            let SettingsDraft::Beads { row, model, .. } =
                &p.app.controller.settings_pending().unwrap().draft
            else {
                panic!()
            };
            row.beads
                .iter()
                .map(|b| model.preview(b).unwrap().expect("gem preview"))
                .collect::<Vec<_>>()
        };
        for (key, d) in [
            ("start", [11., 2.]),
            ("end", [-11., -2.]),
            ("spacing", [9., 1.]),
            ("zoffset", [0., 9.]),
            ("roll", [7., -11.]),
            ("size", [4., -11.]),
            ("endsize", [0., 9.]),
        ] {
            let before = snapshot(&p);
            p.drag(key, egui::vec2(d[0], d[1]));
            assert!(before != snapshot(&p), "{key}: {}", p.app.status.message());
        }
        let count = snapshot(&p).len();
        p.cmd("Enter");
        assert_eq!(p.app.controller.document().entities.len(), 2 + count);
        assert!(p.app.controller.document().entities.contains_key(&ids[0]));
        p.app.controller.undo().unwrap();
        assert_eq!(p.app.controller.document().entities.len(), 2);
    });
}

#[test]
fn surface_guide_select_and_click_snap_to_curve_on_the_target() {
    viewport_test(|| {
        let mut c = Controller::new(
            Document::with_template_tolerance("Surface guide"),
            Default::default(),
        )
        .unwrap();
        let target = plane_entity(&mut c);
        let curve = lamynus_core::model::Entity::new(
            "Guide",
            Geometry::Curve(Curve::Line {
                start: [0., 2., 0.],
                end: [7., 2., 0.],
                domain: [0., 1.],
            }),
            None,
        );
        let guide = insert(&mut c, curve);
        c.select_objects(&[target]).unwrap();
        let mut p = Pointer::new(c, 18.);
        p.cmd("gvOrientOnSurface");
        p.cmd("Curve");
        p.click(p.project([3., 2., 0.]));
        p.refresh();
        assert!(
            !p.app.controller.bead_model_needs_pick(),
            "curve pick: {}",
            p.app.status.message()
        );
        p.click(p.project([4., 4., 0.]));
        p.refresh();
        let SettingsDraft::SurfaceBead { placed, .. } =
            &p.app.controller.settings_pending().unwrap().draft
        else {
            panic!()
        };
        assert_eq!(placed.len(), 1);
        assert!((placed[0].point[0] - 4.).abs() < 0.01 && (placed[0].point[1] - 2.).abs() < 1e-6);
        p.cmd("Enter");
        assert_eq!(labels(&p.app.controller, "Bead").len(), 1);
        p.app.controller.undo().unwrap();
        assert!(p.app.controller.document().entities.contains_key(&guide));
    });
}

#[test]
fn selecting_a_head_and_clicking_pull_to_rail_in_f6_stages_the_move() {
    viewport_test(|| {
        let mut c = gem_controller(&[[0.; 3]]);
        c.submit("gvHeadBuilder").unwrap();
        c.submit("Enter").unwrap();
        let mut head = c
            .document()
            .entities
            .values()
            .find(|e| e.label == "Prong")
            .unwrap()
            .clone();
        head.placement = Transform::translation([3., 0., 0.]);
        let Geometry::Mesh(m) = &head.geometry else {
            panic!()
        };
        let center = head.placement.point(m.vertices[0]).unwrap();
        let id = head.id;
        let rail = lamynus_core::model::Entity::new(
            "Ring Rail",
            Geometry::Curve(Curve::Circle {
                center: [0.; 3],
                x: [1., 0., 0.],
                y: [0., 1., 0.],
                radius: 5.,
                domain: [0., 1.],
                angle_domain: None,
            }),
            None,
        );
        let mut doc = Document::new("F6 Head");
        doc.entities.insert(id, head);
        doc.entities.insert(rail.id, rail);
        let mut p = Pointer::new(Controller::new(doc, Default::default()).unwrap(), 16.);
        p.click(p.project(center));
        assert!(p.app.controller.selected().contains(&id));
        p.frame(vec![Event::Key {
            key: egui::Key::F6,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        p.refresh();
        let at = p
            .label("Pull to Rail")
            .or_else(|| p.label("Pull to Ring Rail"))
            .expect("F6 action for a tagged head");
        p.click(at);
        assert!(
            matches!(p.app.controller.settings_pending().map(|p|&p.draft),Some(SettingsDraft::Pull{targets,..}) if targets==&[id])
        );
        let before = p.app.controller.document().entities[&id].placement;
        p.cmd("Enter");
        assert_ne!(before, p.app.controller.document().entities[&id].placement);
        p.app.controller.undo().unwrap();
        assert_eq!(before, p.app.controller.document().entities[&id].placement);
    });
}

#[test]
fn prong_editor_pick_add_set_gem_and_drag_in_the_viewport() {
    viewport_test(|| {
        let mut c = gem_controller(&[[-2., 0., 0.], [2., 0., 0.]]);
        c.submit("gvProngAdder").unwrap();
        c.submit("Mode=4 Prongs 0 Degrees").unwrap();
        c.submit("Enter").unwrap();
        c.clear_selection();
        let mut p = Pointer::new(c, 13.);
        p.cmd("gvProngEditor");
        let id = labels(&p.app.controller, "Prong")[0];
        let payload = ProngPayload::from_extension(
            p.app.controller.document().entities[&id]
                .extension(PRONG_SLOT)
                .unwrap(),
        )
        .unwrap();
        let at = p.project(
            payload
                .site
                .frame
                .point([0., 0., payload.site.height_mm * 0.8])
                .unwrap(),
        );
        p.click(at);
        p.refresh();
        let add = p.label("Add Prong").expect("prong editor panel");
        p.click(add);
        p.refresh();
        let set = p.label("Set Gem").expect("Set Gem");
        p.click(set);
        p.click(p.project([2., 0., 0.]));
        p.refresh();
        let read = |p: &Pointer| {
            let SettingsDraft::Editor {
                added,
                active_index,
                pick_gem,
                ..
            } = &p.app.controller.settings_pending().unwrap().draft
            else {
                panic!()
            };
            assert_eq!(added.len(), 1);
            assert!(!pick_gem);
            (*active_index, added[0].0.clone())
        };
        let (active, site) = read(&p);
        assert!((site.anchor_center[0] - 2.).abs() < 1e-6);
        p.drag_id(
            Id::new(("prong_vch", p.view.title(), "height", active)),
            egui::vec2(0., -12.),
        );
        assert_ne!(site.height_mm, read(&p).1.height_mm);
        p.cmd("Enter");
    });
}

#[test]
fn prong_builder_large_and_small_handles_follow_projected_axes_at_two_zooms() {
    viewport_test(|| {
        for (eye, zoom) in [([6., -20., 14.], 18.), ([-9., -18., 10.], 12.)] {
            let (mut doc, mut ids) = gem_document(&[[-3., 0., 0.]]);
            let mut large = gem_entity("Large", &GemSpec::round(4., 3.).unwrap(), None).unwrap();
            place(&mut large, [3., 0., 0.]);
            ids.push(large.id);
            doc.entities.insert(large.id, large);
            let mut controller = Controller::new(doc, Default::default()).unwrap();
            controller.select_objects(&ids).unwrap();
            let mut p = Pointer::new(controller, zoom);
            p.app
                .controller
                .workspace
                .views
                .get_mut(&p.view)
                .unwrap()
                .camera = Camera::orthographic(eye, [0.; 3], [0., 0., 1.], zoom).unwrap();
            p.cmd("gvProngAdder");
            p.cmd("Mode=4 Prongs 0 Degrees");
            for (group, tag) in [
                (0, "dia"),
                (0, "height"),
                (0, "drop"),
                (0, "nudge"),
                (0, "fillet"),
                (0, "taper"),
                (0, "rotate"),
                (1, "dia"),
                (1, "height"),
            ] {
                let read = |p: &Pointer| {
                    let SettingsDraft::Prongs { params, set, .. } =
                        &p.app.controller.settings_pending().unwrap().draft
                    else {
                        panic!()
                    };
                    let site = if group == 0 {
                        set.sites
                            .iter()
                            .max_by(|a, b| a.diameter_mm.total_cmp(&b.diameter_mm))
                    } else {
                        set.sites
                            .iter()
                            .min_by(|a, b| a.diameter_mm.total_cmp(&b.diameter_mm))
                    }
                    .unwrap();
                    let v = match (group, tag) {
                        (1, "height") => params.small_height_mm,
                        (1, _) => params.small_diameter_mm,
                        (_, "height") => params.large_height_mm,
                        (_, "drop") => params.drop_mm,
                        (_, "nudge") => params.nudge,
                        (_, "fillet") => params.fillet,
                        (_, "taper") => params.taper,
                        (_, "rotate") => params.rotate_deg,
                        _ => params.large_diameter_mm,
                    };
                    (site.frame, v, set.sites.clone(), params.clone())
                };
                let (frame, v, sites, params) = read(&p);
                let axis = if matches!(tag, "height" | "drop" | "fillet") {
                    frame.z
                } else {
                    frame.x
                };
                let length = if matches!(tag, "drop" | "fillet" | "nudge") {
                    -10.
                } else {
                    10.
                };
                let dir = p.project(std::array::from_fn(|i| frame.origin[i] + axis[i]))
                    - p.project(frame.origin);
                p.drag_id(
                    Id::new(("prong_vch", p.view.title(), tag, group as usize)),
                    dir.normalized() * length,
                );
                let (_, changed, other, new_params) = read(&p);
                assert_ne!(v, changed, "{zoom} {group} {tag}");
                let body =
                    |sites: &[lamynus_core::settings::prong::ProngSite],
                     params: &lamynus_core::settings::prong::ProngParams| {
                        sites
                            .iter()
                            .map(|s| lamynus_core::settings::prong::build_prong(s, params).unwrap())
                            .collect::<Vec<_>>()
                    };
                assert!(
                    body(&sites, &params) != body(&other, &new_params),
                    "{tag} must change the bodies"
                );
            }
        }
    });
}

#[test]
fn prong_and_bead_reject_the_hole_of_a_translated_trimmed_nurbs_face() {
    viewport_test(|| {
        use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
        let limits = Default::default();
        let surface =
            lamynus_core::surface_kernel::plane([0.; 3], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits)
                .unwrap();
        let mut doc = Document::with_template_tolerance("Trimmed setting support");
        let mut face =
            lamynus_core::model::Entity::new("Patch", Geometry::Surface(surface.clone()), None);
        let trim = TrimmedSurface {
            underlying: surface,
            outer: vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
            inners: vec![vec![[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]]],
            reversed: false,
        };
        set_trimmed_surface(&mut face, &trim, &limits).unwrap();
        face.placement = Transform::translation([-3., -3., 1.]);
        let id = face.id;
        doc.entities.insert(id, face);
        for name in ["gvProngOnSurface", "gvOrientOnSurface"] {
            let mut c = Controller::new(doc.clone(), limits).unwrap();
            c.select_objects(&[id]).unwrap();
            let mut p = Pointer::new(c, 17.);
            p.cmd(name);
            for (world, count) in [
                ([2., 2., 1.], 0),
                ([0., 0., 1.], 1),
                ([2., 2., 1.], 1),
                ([-2.6, 0., 1.], 1),
            ] {
                p.click(p.project(world));
                p.refresh();
                let n = match &p.app.controller.settings_pending().unwrap().draft {
                    SettingsDraft::ProngSurface { placed, .. } => placed.len(),
                    SettingsDraft::SurfaceBead { placed, .. } => placed.len(),
                    _ => panic!(),
                };
                assert_eq!(n, count, "{name} {world:?}");
                if count == 0 {
                    assert!(p.app.controller.submit("Enter").is_err());
                    assert_eq!(p.app.controller.document().entities.len(), 1);
                }
            }
            p.cmd("Enter");
            assert_eq!(p.app.controller.document().entities.len(), 2);
            p.app.controller.undo().unwrap();
            assert_eq!(p.app.controller.document().entities.len(), 1);
        }
    });
}
