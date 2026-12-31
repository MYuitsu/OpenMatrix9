// SPDX-License-Identifier: LGPL-2.1-or-later
//! Native input regression. Set LAMYNUS_CONFIG_DIR to a disposable profile with Matrix enabled.
//! Only this example's own window receives events. No OS-level input is generated.
use eframe::{
    App,
    egui::{self, Event, Modifiers, Pos2},
};
use lamynus_addon_geom::mesh::{self, Frame};
use lamynus_addons::settings::SettingValue;
use lamynus_app::ui::MatrixApp;
use lamynus_core::{
    geometry::{Geometry, Mesh},
    identity::ObjectId,
    model::{Document, Entity},
};
use lamynus_scene::{camera::Viewport, workspace::ViewId};
use std::{cell::Cell, rc::Rc};

struct Replay {
    app: MatrixApp,
    step: usize,
    size: Option<Pos2>,
    rail: ObjectId,
    block: ObjectId,
    left: ObjectId,
    right: ObjectId,
    done: Rc<Cell<bool>>,
}

impl Replay {
    fn new(done: Rc<Cell<bool>>) -> Self {
        let mut doc = Document::with_template_tolerance("Tools modifiers");
        let mut put = |name: &str, geometry| {
            let item = Entity::new(name, geometry, None);
            let id = item.id;
            doc.entities.insert(id, item);
            id
        };
        let mesh = |m: mesh::Mesh| {
            Geometry::Mesh(Mesh {
                vertices: m.vertices,
                faces: m.triangles.into_iter().map(|t| t.to_vec()).collect(),
                normals: vec![],
                colors: vec![],
                corner_uvs: vec![],
            })
        };
        let rail = put(
            "Rail",
            Geometry::Curve(lamynus_core::ring_size::front_rail([0.; 3], 18.).unwrap()),
        );
        let band = put(
            "Band",
            mesh(mesh::torus(10., 1., 48, 12).placed(&Frame::new(
                [0.; 3],
                [0., -1., 0.],
                [1., 0., 0.],
            ))),
        );
        let block = put("Block", mesh(mesh::cuboid([-6., -7., -2.], [6., -4., 0.])));
        let left = put(
            "Left",
            mesh(mesh::cuboid([-7., -6.5, -3.], [-4., -4.5, 1.])),
        );
        let right = put("Right", mesh(mesh::cuboid([4., -6.5, -3.], [7., -4.5, 1.])));
        let mut app = MatrixApp::new(doc).unwrap();
        app.attach_addons();
        let c = &mut app.controller;
        c.select_objects(&[rail, band]).unwrap();
        c.submit("BuilderResize").unwrap();
        c.submit("SizeSystem=vnm").unwrap();
        c.set_builder_text("rs_sizes", "16.51, 18.13").unwrap();
        Self {
            app,
            step: 0,
            size: None,
            rail,
            block,
            left,
            right,
            done,
        }
    }

    fn project(&self, x: f64, y: f64) -> Pos2 {
        let id = ViewId::LookingDown;
        let rect = self.app.view_rects[&id];
        let viewport = Viewport {
            origin: [rect.left() as f64, rect.top() as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let [x, y] = self.app.controller.workspace.views[&id]
            .camera
            .project([x, y, 0.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let p = egui::pos2(x as f32, y as f32);
        assert!(rect.contains(p));
        p
    }

    fn sizes(&self, expected: &str) {
        let actual = self
            .app
            .controller
            .addon_builder()
            .unwrap()
            .value("rs_sizes");
        println!("frame {} sizes {actual:?}", self.step);
        assert_eq!(actual, Some(&SettingValue::Str(expected.into())));
    }

    fn selected(&self, expected: &[ObjectId]) {
        let actual = self.app.controller.selected_ordered();
        println!("frame {} selection {actual:?}", self.step);
        assert_eq!(actual, expected);
    }
}

fn pointer(raw: &mut egui::RawInput, pos: Pos2, mods: Modifiers, pressed: Option<bool>) {
    raw.events.push(Event::ModifiersChanged(mods));
    raw.events.push(Event::PointerMoved(pos));
    if let Some(pressed) = pressed {
        raw.events.push(Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        });
        if !pressed {
            raw.events.push(Event::ModifiersChanged(Modifiers::NONE));
        }
    }
}

impl App for Replay {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        raw.focused = true;
        raw.events.clear();
        let ctrl = Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        let shift = Modifiers::SHIFT;
        let n = self.step;
        self.step += 1;
        let key = |key, pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        match n {
            4..=6 | 9..=11 => pointer(
                raw,
                self.size.expect("visible VNM size button"),
                ctrl,
                match n {
                    4 | 9 => None,
                    5 | 10 => Some(true),
                    _ => Some(false),
                },
            ),
            8 => self.sizes("16.51, 18.13, 12.25"),
            13 => {
                self.sizes("16.51, 18.13");
                self.app.controller.submit("SizeSystem=us").unwrap();
                self.sizes("6, 8");
                let c = &mut self.app.controller;
                c.submit("").unwrap();
                assert_eq!(c.document().entities.len(), 7);
                c.undo().unwrap();
                assert_eq!(c.document().entities.len(), 5);
                println!("Resize generated two outputs and Undo restored five sources");
            }
            17 => {
                let c = &mut self.app.controller;
                c.select_objects(&[self.block]).unwrap();
                for input in [
                    "BooleanBuilder",
                    "Mode=Difference",
                    "OneByOne=Yes",
                    "KeepCutters=Yes",
                    "",
                ] {
                    c.submit(input).unwrap();
                }
                assert!(c.addon_collects_objects());
                println!("{}", c.prompt_text());
            }
            21..=23 => pointer(
                raw,
                self.project(-7., -5.5),
                Modifiers::NONE,
                if n == 21 { None } else { Some(n == 22) },
            ),
            25 => self.selected(&[self.block, self.left]),
            26..=28 => pointer(
                raw,
                self.project(7., -5.5),
                shift,
                if n == 26 { None } else { Some(n == 27) },
            ),
            30 => self.selected(&[self.block, self.left, self.right]),
            31 | 32 => pointer(raw, self.project(8.5, -3.), ctrl, (n == 32).then_some(true)),
            33 => pointer(raw, self.project(7., -5.), ctrl, None),
            34 | 35 => pointer(raw, self.project(5., -8.), ctrl, (n == 35).then_some(false)),
            38 => {
                self.selected(&[self.left]);
                // The band also deselected the locked-in target. It must still
                // be cut, and the removed right cutter must not be applied.
                self.app.controller.submit("").unwrap();
            }
            39..=499 if self.app.controller.boolean_builder_worker_pending() => {}
            39..=499 => {
                let c = &mut self.app.controller;
                assert_eq!(c.coordinator().undo_len(), 1);
                let Geometry::Mesh(result) = &c.document().entities[&self.block].geometry else {
                    panic!("missing cut mesh")
                };
                let volume = mesh::Mesh {
                    vertices: result.vertices.clone(),
                    triangles: result
                        .faces
                        .iter()
                        .map(|f| f.as_slice().try_into().unwrap())
                        .collect(),
                }
                .volume();
                println!("Boolean volume after Ctrl-band {volume} mm3");
                assert!((volume - 64.).abs() < 1e-6);
                c.undo().unwrap();
                assert_eq!(c.coordinator().undo_len(), 0);
                c.select_objects(&[]).unwrap();
                c.submit("gvRPSupport").unwrap();
                c.submit("SupportType=Blend").unwrap();
                c.submit("BlendContinuity=Tangency").unwrap();
                self.step = 501;
            }
            500 => panic!("Boolean worker stalled"),
            503..=505 => {
                let expected = ["Tangency", "Continuity", "Position"][n - 503];
                assert!(
                    self.app
                        .controller
                        .prompt_text()
                        .contains(&format!("BlendContinuity={expected}"))
                );
                println!("{}", self.app.controller.prompt_text());
                raw.events.extend([
                    key(egui::Key::L, true),
                    Event::Text("l".into()),
                    key(egui::Key::L, false),
                ]);
            }
            506 => {
                assert!(
                    self.app
                        .controller
                        .prompt_text()
                        .contains("BlendContinuity=Tangency")
                );
                println!("{}", self.app.controller.prompt_text());
                assert!(self.app.transcript.draft().is_empty());
                raw.events
                    .extend([key(egui::Key::Escape, true), key(egui::Key::Escape, false)]);
            }
            510 => {
                assert!(self.app.controller.addon_session().is_none());
                assert_eq!(self.app.controller.coordinator().undo_len(), 0);
                println!("L L L Esc left the window running with no pending command");
                let c = &mut self.app.controller;
                c.select_objects(&[self.rail]).unwrap();
                for cmd in ["gvProfileEndCap", "Flip=No", "Amount=2.5"] {
                    c.submit(cmd).unwrap();
                }
            }
            513..=516 => {
                let c = &self.app.controller;
                let handle = &c.addon_session().unwrap().reply.state["builder_handles"][0];
                let position: [f64; 3] = serde_json::from_value(handle["pos"].clone()).unwrap();
                let axis: [f64; 3] = serde_json::from_value(handle["axis"].clone()).unwrap();
                let target = match n {
                    513 | 514 => 2.5,
                    515 => 3.87,
                    _ => 4.26,
                };
                let delta = (target - handle["value"].as_f64().unwrap())
                    / handle["scale"].as_f64().unwrap();
                let pos =
                    self.project(position[0] + axis[0] * delta, position[1] + axis[1] * delta);
                pointer(
                    raw,
                    pos,
                    shift,
                    match n {
                        514 => Some(true),
                        516 => Some(false),
                        _ => None,
                    },
                );
            }
            519 => {
                let c = &mut self.app.controller;
                println!("Shift release {}", c.prompt_text());
                assert_eq!(
                    c.addon_builder().unwrap().value("pec_amount"),
                    Some(&SettingValue::Float(4.3))
                );
                c.submit("").unwrap();
                assert_eq!(c.document().entities.len(), 6);
                assert!(c.document().entities.contains_key(&self.rail));
                c.undo().unwrap();
                assert_eq!(c.document().entities.len(), 5);
                assert_eq!(c.coordinator().undo_len(), 0);
                self.done.set(true);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            _ => {}
        }
        self.app.raw_input_hook(ctx, raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.show(ui);
        let ctx = ui.ctx();
        if self.step <= 12 {
            let layers: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
            self.size = ctx.graphics(|g| {
                layers
                    .iter()
                    .filter_map(|&layer| g.get(layer))
                    .flat_map(|list| list.all_entries())
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == "12.25" => {
                            let center = t.pos + t.galley.size() * 0.5;
                            s.clip_rect.contains(center).then_some(center)
                        }
                        _ => None,
                    })
            });
        }
        ctx.request_repaint();
    }
}

fn main() {
    let profile = std::env::var_os("LAMYNUS_CONFIG_DIR").expect("set a disposable LAMYNUS_CONFIG_DIR");
    assert!(std::path::Path::new(&profile).join("extensions").is_dir());
    let done = Rc::new(Cell::new(false));
    let flag = done.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1400., 920.]),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Lamynus Tools modifier replay",
        options,
        Box::new(move |_| Ok(Box::new(Replay::new(flag)))),
    )
    .unwrap();
    assert!(done.get(), "window closed before all gestures completed");
    println!("PASS Tools modifier replay");
}
