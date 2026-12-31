// SPDX-License-Identifier: LGPL-2.1-or-later
//! Opt-in native-window benchmark. Never run on an existing document.
use super::*;
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, Transform},
    model::{Definition, Document, Entity},
};
use lamynus_scene::{camera::Viewport, scene::PickIntent, workspace::DisplayMode};

pub(super) fn step(
    a: &mut SphereBooleanAudit,
    app: &mut MatrixApp,
    ctx: &egui::Context,
) -> Result<()> {
    let id = ViewId::Perspective;
    ctx.request_repaint();
    if a.frame == 0 {
        if app.interaction_log.is_none()
            || !app.controller.document().entities.is_empty()
            || app.controller.coordinator().undo_len() != 0
            || app.controller.document().definitions.len() != 0
        {
            return Err(lamynus_core::Error::Invalid("gem audit requires empty startup"));
        }
        a.frame = 1;
        a.started = Instant::now();
        let mut doc = Document::with_template_tolerance("100000 Round gems");
        let spec = lamynus_core::gem::GemSpec::round(1.5, 0.93)?;
        let leaf = lamynus_core::gem::gem_entity("Round", &spec, None)?;
        let definition = Definition::new("Round 1.5", vec![leaf]);
        let key = definition.id;
        doc.definitions.insert(key, definition);
        for i in 0..100_000 {
            let mut e = Entity::new("Gem", Geometry::Instance(key), None);
            e.placement = Transform::translation([
                ((i % 400) as f64 - 199.5) * 1.7,
                ((i / 400) as f64 - 124.5) * 1.7,
                0.,
            ]);
            doc.entities.insert(e.id, e);
        }
        // Keep production document limits intact. Admission also accounts for
        // the definition and temporary snapshots while a scene is published.
        let limits = Limits {
            max_bytes: 4 << 30,
            max_objects: 500_000,
            max_points: 100_000_000,
            max_nodes: 100_000_000,
            ..Limits::default()
        };
        app.controller = crate::session::Controller::new(doc, limits)?;
        a.owns_throwaway = true;
        app.controller.workspace.active = id;
        app.controller.workspace.maximized = Some(id);
        let view = app.controller.workspace.views.get_mut(&id).unwrap();
        view.mode = DisplayMode::Shaded;
        view.camera.fit_bounds([0.; 3], 410., 1., 1.1)?;
        let scene = app.controller.scene().unwrap();
        assert_eq!(scene.objects.len(), 100_000);
        let lamynus_scene::scene::RenderBuffers::Mesh {
            triangles, edges, ..
        } = scene.objects[0].buffers.as_ref()
        else {
            return Err(lamynus_core::Error::Invalid("expected mesh"));
        };
        let info = serde_json::json!({"objects":scene.objects.len(),"triangles_per_gem":triangles.len(),"edges":edges.len()});
        a.record(app, "gem_setup", info);
        return Ok(());
    }
    if a.started.elapsed() > Duration::from_secs(300) {
        return Err(lamynus_core::Error::Invalid("gem audit timeout"));
    }
    let Some(port) = app.gpu_viewports.get(&id) else {
        return Ok(());
    };
    if let Some(error) = port.preparation_error() {
        return Err(lamynus_core::Error::Io(error.into()));
    }
    let view = &app.controller.workspace.views[&id];
    let scene = app.controller.scene().unwrap();
    if !port.displays_content(
        scene,
        app.controller.selection_state().revision,
        app.controller.preview_revision(),
        view.cplane.revision,
        app.controller.solid_boolean_two_hidden_sources(),
        view.mode,
    ) || port.displayed_camera() != Some(&view.camera)
    {
        return Ok(());
    }
    let Some(stats) = port.published_frame_stats() else {
        return Ok(());
    };
    if stats.visible == 0 || stats.objects != 100_000 {
        return Err(lamynus_core::Error::Invalid("wrong GPU scene"));
    }
    let now = Instant::now();
    let ms = now.duration_since(a.deadline.min(now)).as_secs_f64() * 1000.;
    let info = serde_json::json!({"ms":ms,"size":port.published_image().map(|p|p.1),"visible":stats.visible,"draws":stats.draw_calls,"objects":stats.objects});
    a.record(app, "gem_presented", info);
    let n = a.frame;
    a.frame += 1;
    a.deadline = Instant::now();
    a.stage = match n {
        1..=4 => 0,
        5..=44 => 1,
        45..=84 => 2,
        85..=90 => 3,
        _ => 4,
    };
    match a.stage {
        0 | 1 => app
            .controller
            .workspace
            .views
            .get_mut(&id)
            .unwrap()
            .camera
            .orbit(0.01, 0.)?,
        2 => app
            .controller
            .workspace
            .views
            .get_mut(&id)
            .unwrap()
            .camera
            .zoom(if n <= 64 { 1.012 } else { 1. / 1.012 })?,
        3 => {
            let r = app.view_rects[&id];
            let vp = Viewport {
                origin: [r.min.x as f64, r.min.y as f64],
                size: [r.width() as f64, r.height() as f64],
            };
            let camera = &app.controller.workspace.views[&id].camera;
            let screen = camera
                .project([(n as f64 - 87.5) * 17. + 0.85, 0.85, 0.], vp)?
                .unwrap()
                .screen;
            let hit = app
                .controller
                .scene()
                .unwrap()
                .pick(screen, camera, vp, 4., PickIntent::Select)?
                .ok_or(lamynus_core::Error::Missing("gem pick"))?;
            let pick = a.deadline.elapsed().as_secs_f64() * 1000.;
            let old = app.controller.selection_state().revision;
            app.controller.select_objects(&[hit.root])?;
            if old == app.controller.selection_state().revision {
                return Err(lamynus_core::Error::Invalid("unchanged selection"));
            }
            a.record(app,"gem_pick",serde_json::json!({"pick_ms":pick,"select_ms":a.deadline.elapsed().as_secs_f64()*1000.-pick,"root":hit.root}));
        }
        _ => {
            a.record(app, "gem_end", serde_json::json!({}));
            a.done = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    Ok(())
}
