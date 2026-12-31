// SPDX-License-Identifier: LGPL-2.1-or-later
//! Replay press, move and release independently. Only advance after the exact
//! document and preview revision are published to the egui viewport texture.
use super::super::*;
use crate::session::sculpt::DensityAction;
use lamynus_core::{
    geometry::{Geometry, Mesh},
    model::Entity,
};
use std::{cell::RefCell, io::Write, time::Instant};

thread_local! { static BENCH:RefCell<Option<Bench>>=const{RefCell::new(None)}; }
struct Bench {
    stage: u8,
    trial: usize,
    total: usize,
    since: Instant,
    expected: u64,
    history: usize,
    durations: [f64; 3],
    log: std::fs::File,
    input_us: u128,
    screen: std::fs::File,
}
fn unix_us() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_micros()
}

/// Painted with the viewport texture. A separate Win32 probe samples these
/// pixels from the compositor and only retains the decoded revision and time.
pub(in crate::ui) fn marker(ctx: &egui::Context, revision: u64) {
    if let Some(path) = std::env::var_os("LAMYNUS_SCULPT_ETW_LOG") {
        thread_local! {static LAST:std::cell::Cell<Option<u64>>=const{std::cell::Cell::new(None)};}
        if LAST.replace(Some(revision)) != Some(revision) {
            let when = unix_us();
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(f, "{revision},{when}");
            }
        }
    }
    if std::env::var_os("LAMYNUS_SCULPT_SCREEN").is_none() {
        return;
    }
    let scale = 1. / ctx.pixels_per_point();
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("sculpt-screen-revision"),
    ));
    for i in 0..33 {
        let col = if i == 0 {
            egui::Color32::MAGENTA
        } else if revision & (1 << (i - 1)) != 0 {
            egui::Color32::GREEN
        } else {
            egui::Color32::BLACK
        };
        p.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2((32 + 6 * i) as f32 * scale, 32. * scale),
                egui::vec2(6. * scale, 6. * scale),
            ),
            0.,
            col,
        );
    }
}
fn torus(u: usize, v: usize) -> Document {
    let mut vertices = Vec::with_capacity(u * v);
    let mut faces = Vec::with_capacity(2 * u * v);
    let id = |i: usize, j: usize| ((i % u) * v + j % v) as u32;
    for i in 0..u {
        for j in 0..v {
            let a = std::f64::consts::TAU * i as f64 / u as f64;
            let b = std::f64::consts::TAU * j as f64 / v as f64;
            let r = 8. + 1.5 * b.cos();
            vertices.push([r * a.cos(), r * a.sin(), 1.5 * b.sin()]);
            let (x, y, z, w) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
            if (i + j) % 2 == 0 {
                faces.extend([vec![x, y, z], vec![x, z, w]]);
            } else {
                faces.extend([vec![x, y, w], vec![y, z, w]]);
            }
        }
    }
    let mut doc = Document::new("Sculpt benchmark ring");
    let e = Entity::new(
        "Ring",
        Geometry::Mesh(Mesh {
            vertices,
            faces,
            colors: vec![],
            normals: vec![],
            corner_uvs: vec![],
        }),
        None,
    );
    doc.entities.insert(e.id, e);
    doc
}
pub(in crate::ui) fn frame(app: &mut MatrixApp, ctx: &egui::Context, raw: &mut egui::RawInput) {
    raw.events.clear();
    raw.focused = true;
    if let Some(v) = raw.viewports.get_mut(&raw.viewport_id) {
        v.focused = Some(true);
    }
    BENCH.with_borrow_mut(|state| {
        let b = state.get_or_insert_with(|| {
            let dense = std::env::var_os("LAMYNUS_SCULPT_MILLION").is_some();
            let doc = if std::env::var_os("LAMYNUS_SCULPT_INPUT_MESH").is_some() {
                app.controller.document().clone()
            } else if dense {
                torus(1000, 500)
            } else {
                torus(320, 160)
            };
            let bounds = *app.controller.coordinator().limits();
            app.controller = Controller::new(doc, bounds).unwrap();
            let cam = &mut app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::Perspective)
                .unwrap()
                .camera;
            cam.eye = [0., -38., 24.];
            cam.target = [0.; 3];
            cam.up = [0., 0., 1.];
            cam.revision += 1;
            let brush = std::env::var("LAMYNUS_SCULPT_BRUSH").unwrap_or_else(|_| "Brush".into());
            app.open_sculpt(&format!("Sculpt {brush}"));
            let mut preparation=app.controller.prepare_sculpt_candidate();
            let axis = std::env::var("LAMYNUS_SCULPT_AXES").unwrap_or_else(|_| "X".into());
            app.sculpt.as_mut().unwrap().mirror_axes = ["X", "Y", "Z"].map(|v| axis.contains(v));
            if preparation.is_ok() && std::env::var_os("LAMYNUS_SCULPT_DYNAMIC").is_some(){
                preparation=app.controller.sculpt_density(DensityAction::Dynamic(0.13));
            }
            let mut log =
                std::fs::File::create(std::env::var_os("LAMYNUS_SCULPT_BENCH").unwrap()).unwrap();
            writeln!(
                log,
                "trial,press_publish_ms,move_publish_ms,release_publish_ms,triangles"
            )
            .unwrap();
            if let Err(ref error)=preparation{writeln!(log,"refused during preparation: {error}").unwrap();}
            let total = std::env::var("LAMYNUS_SCULPT_TRIALS")
                .ok()
                .and_then(|x| x.parse().ok())
                .unwrap_or(100);
            Bench {
                input_us: 0,
                screen: std::fs::File::create(
                    std::path::PathBuf::from(std::env::var_os("LAMYNUS_SCULPT_BENCH").unwrap())
                        .with_extension("input.csv"),
                )
                .unwrap(),
                stage: if preparation.is_ok(){0}else{4},
                trial: 0,
                total,
                since: Instant::now(),
                expected: 0,
                history: 0,
                durations: [0.; 3],
                log,
            }
        });
        ctx.request_repaint();
        if b.stage == 4 || b.trial >= b.total {
            app.audit_window_close(ctx);
            return;
        }
        let current = app.controller.preview_revision();
        let visible = app.controller.scene().is_some_and(|s| {
            app.gpu_viewports
                .get(&ViewId::Perspective)
                .is_some_and(|v| v.displays_scene(s) && v.displayed_preview() == Some(current))
        });
        if b.since.elapsed().as_secs() > 30 {
            writeln!(
                b.log,
                "failed at trial {} stage {} revision {} expected change after {}",
                b.trial, b.stage, current, b.expected
            )
            .unwrap();
            b.stage = 4;
            return;
        }
        if !visible
            || (b.stage > 0 && b.expected == current)
            || (b.stage == 3 && app.controller.sculpt_finishing())
        {
            return;
        }
        if let Some(ack) = std::env::var_os("LAMYNUS_SCULPT_SCREEN")
            && std::fs::read_to_string(ack)
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                != Some(current)
        {
            return;
        }
        let Some(rect) = app.view_rects.get(&ViewId::Perspective) else {
            return;
        };
        let viewport = lamynus_scene::camera::Viewport {
            origin: [rect.min.x as f64, rect.min.y as f64],
            size: [rect.width() as f64, rect.height() as f64],
        };
        let cam = &app.controller.workspace.views[&ViewId::Perspective].camera;
        let xy = cam
            .project([3., -7.7, 1.], viewport)
            .unwrap()
            .unwrap()
            .screen;
        let start = egui::pos2(xy[0] as f32, xy[1] as f32);
        let end = start + egui::vec2(29., 8.);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        if b.stage > 0 {
            writeln!(
                b.screen,
                "{},{},{},{}",
                b.trial + 1,
                b.stage,
                current,
                b.input_us
            )
            .unwrap();
            b.durations[usize::from(b.stage) - 1] = b.since.elapsed().as_secs_f64() * 1000.;
        }
        match b.stage {
            0 => {
                b.history = app.controller.coordinator().undo_len();
                raw.events
                    .extend([egui::Event::PointerMoved(start), button(start, true)]);
                if app
                    .sculpt
                    .as_ref()
                    .is_some_and(|s| s.brush == "Sculpt Drag")
                {
                    raw.events
                        .push(egui::Event::PointerMoved(start + egui::vec2(8., 0.)));
                }
            }
            1 => raw.events.push(egui::Event::PointerMoved(end)),
            2 => raw.events.push(button(end, false)),
            _ => {
                if app.controller.coordinator().undo_len() != b.history + 1 {
                    writeln!(b.log, "stroke did not commit").unwrap();
                    b.stage = 4;
                    return;
                }
                let tris = app.controller.sculpt_density_info().unwrap().3;
                writeln!(
                    b.log,
                    "{},{:.3},{:.3},{:.3},{}",
                    b.trial + 1,
                    b.durations[0],
                    b.durations[1],
                    b.durations[2],
                    tris
                )
                .unwrap();
                b.log.flush().unwrap();
                app.controller.undo().unwrap();
                b.trial += 1;
            }
        }
        b.expected = current;
        b.stage = (b.stage + 1) % 4;
        b.input_us = unix_us();
        b.since = Instant::now();
    });
}
