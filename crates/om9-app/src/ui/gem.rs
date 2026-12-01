// SPDX-License-Identifier: LGPL-2.1-or-later
//! Floating windows of the gem tools (`OM9-L2-04-09`).
//!
//! The window is a view of the session state only: every control edits the preview, and the
//! single Apply button commits one transaction through `Controller::gem_apply`. Cancel drops
//! the session, so no phantom document object ever exists.
use eframe::egui;

use super::MatrixApp;
use crate::session::{
    gem::{GemPropertiesEditor, GemSession, GemTool, LOADER_GALLERY_COLUMNS, gem_library, material_color},
    gem_placement::{GemBuilderPick, GemPlacementSession, GemPlacementTool},
};
use om9_core::{
    Error, Result,
    gem::{GemAsset, GemCut, GemShape, GemSize, GemSpec, build_mesh, girdle_outline, table_outline},
    gem_edits::{DIAMOND_DENSITY_G_CM3, gem_weight, material_density},
    gem_placement::RowFit,
    identity::ObjectId,
    model::Document,
};
use om9_core::geometry::{Geometry, Mesh, Transform};
use om9_scene::camera::{Camera, Viewport};

pub(super) mod placement_art;
use placement_art::Illustration;

/// Project one gem mesh as deduplicated triangle/quad edges. A preview is a wireframe overlay on
/// the committed scene: it shows the exact body that Apply will insert without touching the
/// document or the scene cache.
pub(crate) fn gem_preview_segments(
    mesh: &Mesh,
    placement: &Transform,
    camera: &Camera,
    viewport: Viewport,
) -> Vec<[egui::Pos2; 2]> {
    let Ok(projector) = camera.projector(viewport) else { return Vec::new(); };
    gem_preview_segments_with_edges(mesh, placement, &projector, &gem_preview_edges(mesh))
}

pub(crate) fn gem_preview_edges(mesh: &Mesh) -> Vec<(u32, u32)> {
    let mut edges = std::collections::BTreeSet::new();
    for face in &mesh.faces {
        for index in 0..face.len() {
            let a = face[index];
            let b = face[(index + 1) % face.len()];
            if a != b && !om9_core::gem::gem_tessellation_edge(mesh, a, b) {
                edges.insert(if a < b { (a, b) } else { (b, a) });
            }
        }
    }
    edges.into_iter().collect()
}

pub(crate) fn gem_preview_segments_with_edges(
    mesh: &Mesh,
    placement: &Transform,
    projector: &om9_scene::camera::PointProjector<'_>,
    edges: &[(u32, u32)],
) -> Vec<[egui::Pos2; 2]> {
    let project = |point: [f64; 3]| -> Option<egui::Pos2> {
        let world = placement.point(point).ok()?;
        let projected = projector.project(world).ok()??;
        Some(egui::pos2(
            projected.screen[0] as f32,
            projected.screen[1] as f32,
        ))
    };
    let projected: Vec<_> = mesh.vertices.iter().copied().map(project).collect();
    let mut segments = Vec::with_capacity(edges.len());
    for &(a, b) in edges {
        let (Some(a), Some(b)) = (
            projected.get(a as usize).copied().flatten(),
            projected.get(b as usize).copied().flatten(),
        ) else {
            continue;
        };
        segments.push([a, b]);
    }
    segments
}

impl MatrixApp {
    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_preview_ui(&self, ui: &mut egui::Ui, view: &om9_scene::workspace::ViewState,
        viewport: Viewport, rect: egui::Rect) {
        self.gem_preview_ui(ui, view, viewport, rect);
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_placement_preview_ui(&self, ui: &egui::Ui, view: &om9_scene::workspace::ViewState,
        viewport: Viewport, rect: egui::Rect) {
        self.gem_placement_preview_ui(ui, view, viewport, rect, false);
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_positioner_handles_ui(&mut self, ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        self.gem_positioner_handles_ui(ui, view_id, view, viewport, rect);
    }

    /// Paint the open gem tool's preview body in the active viewport.
    pub(super) fn gem_preview_ui(
        &self,
        ui: &mut egui::Ui,
        view: &om9_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        let Some(preview) = self.controller.gem_world_preview() else {
            return;
        };
        let painter = ui.painter().with_clip_rect(rect);
        let Some(active) = self.controller.gem_session() else {return};
        let key = egui::Id::new((self.controller.document().id, self.controller.coordinator().epoch(),
            active.shape.tag(), active.cut.tag(), &active.material, active.dimensions.map(f64::to_bits),
            active.layer, active.target, active.replace));
        let color = ui.ctx().data_mut(|data| {
            let cache = egui::Id::new("gem preview layer color");
            if let Some((previous,color)) = data.get_temp::<(egui::Id,egui::Color32)>(cache)
                && previous == key {return color;}
            let [r,g,b,_] = self.controller.gem_preview_color(active);
            let color = egui::Color32::from_rgb(r,g,b);
            data.insert_temp(cache,(key,color));
            color
        });
        if active.tool == GemTool::Positioner && !active.positioner_snapshots.is_empty()
            && let Some(scene) = self.controller.scene() {
            let project = |point| view.camera.project(point, viewport).ok().flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
            let sources: std::collections::BTreeMap<_, _> = active.positioner_targets.iter().enumerate().filter_map(|(index, stamp)| {
                let entity = self.controller.document().entities.get(&stamp.object)?;
                Some((stamp.object, (index, om9_core::top11::inverse_affine(entity.placement).ok()?)))
            }).collect();
            let objects: Vec<_> = scene.objects.iter().filter_map(|object| {
                let (index, inverse) = sources.get(&object.root)?;
                Some((*index, object, inverse.compose(object.transform).ok()?))
            }).collect();
            let detail_limit = pattern_detail_limit(objects.iter().map(|(_, object, _)| *object));
            for (group, snapshot) in active.positioner_snapshots.iter().enumerate() {
                if group < detail_limit {
                    for (index, object, local) in &objects {
                        if let Some(placement) = snapshot.get(*index)
                            && let Ok(transform) = placement.compose(*local) {
                            draw_pattern_occurrence(&painter, object, transform, &project, color);
                        }
                    }
                } else {
                    for placement in snapshot {
                        if let Some(point) = placement.point([0.; 3]).ok().and_then(project) {
                            painter.circle_filled(point, 2., color);
                        }
                    }
                }
            }
            if active.positioner_snapshots.len() > detail_limit {
                painter.text(rect.left_top() + egui::vec2(8., 8.), egui::Align2::LEFT_TOP,
                    "Additional copies shown as points", egui::FontId::proportional(12.), color);
            }
        }
        // Positioner transforms the source body. Preview that same scene
        // occurrence instead of rebuilding a gem from its record.
        if active.tool == GemTool::Positioner && active.positioner_targets.len() > 1 {
            if let Some(scene) = self.controller.scene()
                && let Ok(delta) = self.controller.gem_positioner_group_delta(active) {
                let project = |point| view.camera.project(point, viewport).ok().flatten()
                    .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
                let targets: std::collections::BTreeSet<_> = active.positioner_targets.iter().map(|stamp| stamp.object).collect();
                for object in scene.objects.iter().filter(|object| targets.contains(&object.root)) {
                    if let Ok(transform) = delta.compose(object.transform) {
                        draw_pattern_occurrence(&painter, object, transform, &project, color);
                    }
                }
            }
            return;
        }
        if active.tool == crate::session::gem::GemTool::Positioner
            && let Some(target) = active.target
        {
            if let Some(scene) = self.controller.scene()
                && let Ok(delta) = self.controller.gem_positioner_group_delta(active)
            {
                let project = |point| view.camera.project(point, viewport).ok().flatten()
                    .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
                for object in scene.objects.iter().filter(|object| object.root == target) {
                    if let Ok(transform) = delta.compose(object.transform) {
                        draw_pattern_occurrence(&painter, object, transform, &project, color);
                    }
                }
            }
            // A missing scene is not evidence for a procedural replacement.
            return;
        }
        if view.mode == om9_scene::workspace::DisplayMode::Wireframe
            && active.shape == GemShape::Round && active.cut == GemCut::Diamond
            && preview.mesh.authored_faces().is_some() {
            let mesh = &preview.mesh.mesh;
            let triangles: Vec<_> = mesh.faces.iter().enumerate().flat_map(|(i, face)|
                face[1..].windows(2).map(move |pair| ([face[0],pair[0],pair[1]], i as u32))
            ).collect();
            let guides = om9_core::gem::round_facet_isocurves(&mesh.vertices,&triangles);
            let draw = |placement: Transform| {
                let project = |p| {
                    let screen = view.camera.project(placement.point(p).ok()?, viewport).ok()??.screen;
                    Some(egui::pos2(screen[0] as f32,screen[1] as f32))
                };
                for &[a,b] in &guides {
                    if let (Some(a),Some(b)) = (project(a),project(b)) { painter.line_segment([a,b],egui::Stroke::new(1.,color)); }
                }
            };
            if active.points.is_empty() { draw(preview.placement); }
            else { for &point in active.points.iter().take(128) {draw(Transform::translation(point));} }
        }
        if let Some(session) = self.controller.gem_session() {
            for point in session.points.iter().take(128) {
                for [a, b] in gem_preview_segments(
                    &preview.mesh.mesh, &Transform::translation(*point), &view.camera, viewport,
                ) {
                    painter.line_segment([a, b], egui::Stroke::new(1.2, color));
                }
            }
            if !session.points.is_empty() {
                return;
            }
        }
        let mut painted = false;
        for [a, b] in gem_preview_segments(
            &preview.mesh.mesh,
            &preview.placement,
            &view.camera,
            viewport,
        ) {
            painter.line_segment([a, b], egui::Stroke::new(1.2, color));
            painted = true;
        }
        // An empty projection (or a sliver seen edge-on) still shows where the gem will land.
        if let Ok(world) = preview.placement.point([0.0, 0.0, 0.0])
            && let Ok(Some(point)) = view.camera.project(world, viewport)
        {
            let center = egui::pos2(point.screen[0] as f32, point.screen[1] as f32);
            if !painted {
                painter.circle_stroke(center, 5.0, egui::Stroke::new(1.2, color));
            }
            painter.circle_filled(center, 1.8, color);
        }
    }

    pub(super) fn gem_viewport_click(
        &mut self, ui: &egui::Ui, view: &om9_scene::workspace::ViewState,
        viewport: Viewport, pos: egui::Pos2,
    ) -> Option<Result<()>> {
        let screen = [pos.x.into(), pos.y.into()];
        if let Some(tool) = self.controller.gem_needs_viewport_pick() {
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(
                    screen,
                    &view.camera,
                    viewport,
                    super::pick_tolerance(ui),
                    PickIntent::Select,
                    PickKind::Object,
                )?;
                let document = self.controller.document();
                let hit = hits
                    .iter()
                    .find(|hit| {
                        hit.path.is_empty()
                            && match tool {
                                GemTool::Custom => document.entities.get(&hit.root).is_some_and(
                                    |entity| matches!(entity.geometry, om9_core::geometry::Geometry::Curve(_)),
                                ),
                                GemTool::Positioner => {
                                    om9_core::gem::gem_record_in(document, hit.root).is_some()
                                }
                                _ => false,
                            }
                    })
                    .ok_or(Error::Missing(match tool {
                        GemTool::Custom => "select a closed planar curve",
                        _ => "select a gem",
                    }))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                match tool {
                    GemTool::Custom => self.controller.gem_custom_pick_curve(hit.root),
                    GemTool::Positioner => self.controller.gem_positioner_pick_gem(hit.root),
                    _ => Ok(()),
                }
            })());
        }
        if let Some(session) = self.controller.gem_cluster_session().filter(|session| session.layout_pick) {
            let center = session.tool.uses_center();
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Object)?;
                let hit = hits.iter().find(|hit| hit.path.is_empty() && if center {
                    om9_core::gem::gem_record_in(self.controller.document(), hit.root).is_some()
                } else {
                    self.controller.document().entities.get(&hit.root)
                        .is_some_and(|entity| matches!(entity.geometry, om9_core::geometry::Geometry::Curve(_)))
                }).ok_or(Error::Missing(if center { "select a center gem" } else { "select a curve" }))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                if center { self.controller.gem_cluster_pick_center(hit.root) }
                else { self.controller.gem_cluster_pick_curve(hit.root) }
            })());
        }
        if let Some(pick) = self.controller.gem_cluster_session().and_then(|session| session.orient_pick) {
            return Some((|| {
                use crate::session::gem_cluster::OrientPick;
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Object)?;
                let document = self.controller.document();
                let hit = hits.iter().find(|hit| hit.path.is_empty()
                    && (om9_core::gem::gem_record_in(document, hit.root).is_some() == (pick == OrientPick::Gems)))
                    .ok_or(Error::Missing("select an orient source"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                self.controller.gem_orient_pick_object(hit.root)
            })());
        }
        if let Some(pick) = self.controller.gem_builder_pick() {
            return Some((|| {
                if pick == GemBuilderPick::SplopCenter {
                    let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                    let candidates = om9_scene::osnap::candidates_in_plane(scene, &view.camera, viewport,
                        screen, self.snap_state.settings, None, view.cplane)?;
                    let candidate = om9_scene::osnap::choose(&candidates);
                    if candidate.is_none() && self.snap_state.settings.one_shot.is_some() {
                        return Err(Error::Missing("requested object snap"));
                    }
                    self.validate_snap_anchor(&candidate)?;
                    let point = match candidate {
                        Some(candidate) => candidate.world,
                        None => view.camera.ray(screen, viewport)?.intersect_plane(view.cplane)?
                            .ok_or(Error::Missing("point on construction plane"))?,
                    };
                    self.controller.gem_splop_reference_center(point)?;
                    self.snap_state.accept();
                    return Ok(());
                }
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let kind = if matches!(pick, GemBuilderPick::Surface | GemBuilderPick::CuletSurface | GemBuilderPick::SplopSurface) { PickKind::Face } else { PickKind::Object };
                let hits = scene.pick_kind_all(
                    screen, &view.camera, viewport, super::pick_tolerance(ui), PickIntent::Select, kind,
                )?;
                let document = self.controller.document();
                let hit = hits.iter().find(|hit| hit.path.is_empty() && document.entities.get(&hit.root)
                    .is_some_and(|entity| pick.accepts(document, entity)))
                    .ok_or(Error::Missing(pick.prompt()))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                #[cfg(feature = "occt-brep")]
                if matches!(pick, GemBuilderPick::Surface | GemBuilderPick::SplopSurface) && let om9_scene::scene::Subelement::BrepFace(face) = hit.subset {
                    let candidates = om9_scene::osnap::candidates(scene, &view.camera, viewport, screen, Default::default(), None)?;
                    let witness = candidates.iter().filter_map(|candidate| candidate.surface_source.as_ref())
                        .find(|source| source.source == hit.source && source.path.is_empty() && source.face == Some(face))
                        .and_then(|source| source.face_witness).ok_or(Error::Missing("B-rep face display witness"))?;
                    let ray = view.camera.visible_ray(screen, viewport)?;
                    return self.controller.gem_placement_pick_brep_face(hit.root, face, witness, ray);
                }
                self.controller.gem_placement_pick_target(hit.root)
            })());
        }
        if let Some(pick) = self.controller.gem_edits_session().and_then(|session| session.control_pick) {
            return Some((|| {
                use crate::session::gem_edits::GemControlPick;
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Object)?;
                let document = self.controller.document();
                let hit = hits.iter().find(|hit| hit.path.is_empty() && document.entities.get(&hit.root).is_some_and(|entity| {
                    if pick == GemControlPick::Gems { crate::session::gem_edits::editable_gem(entity).is_some() }
                    else { matches!(entity.geometry, om9_core::geometry::Geometry::Point(_) | om9_core::geometry::Geometry::Curve(_)) }
                })).ok_or(Error::Missing("select a gem control object"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                self.controller.gem_control_pick_object(hit.root)
            })());
        }
        if self.controller.gem_match_needs_pick() || self.controller.gem_style_needs_pick() {
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Object)?;
                let hit = hits.iter().find(|hit| hit.path.is_empty()
                    && om9_core::gem::gem_record_in(self.controller.document(), hit.root).is_some())
                    .ok_or(Error::Missing("select a gem"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                if self.controller.gem_style_needs_pick() {
                    self.controller.gem_style_pick_gem(hit.root)
                } else {
                    self.controller.gem_match_pick_gem(hit.root)
                }
            })());
        }
        if self.controller.gem_pave_needs_surface() {
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Face)?;
                let document = self.controller.document();
                let hit = hits.iter().find(|hit| hit.path.is_empty()
                    && document.entities.get(&hit.root).is_some_and(|entity|
                        matches!(entity.geometry, om9_core::geometry::Geometry::Surface(_))))
                    .ok_or(Error::Missing("select a pave surface"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                self.controller.gem_pave_pick_surface(hit.root)
            })());
        }
        if self.controller.gem_pave_needs_start_point() {
            return Some((|| {
                let ray = view.camera.visible_ray(screen, viewport)?;
                let point = if let Some(point) = ray.intersect_plane(view.cplane)? {
                    point
                } else {
                    return Err(Error::Missing("click a point on the pave surface"));
                };
                self.controller.gem_pave_pick_start_point(point)
            })());
        }
        if self.controller.gem_springs_needs_gems() {
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Object)?;
                let hit = hits.iter().find(|hit| hit.path.is_empty()
                    && self.controller.gem_pave_can_pick_gem(hit.root))
                    .ok_or(Error::Missing("select a gem"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                self.controller.gem_springs_pick_gem(hit.root)
            })());
        }
        if ui.input(|input| input.modifiers.alt)
            && let Some(session) = self.controller.gem_pave_session()
            && session.tool == crate::session::gem_pave::PaveTool::Springs
            && !session.surface_pick && !session.gem_pick
            && let Some(surface) = session.surface {
            return Some((|| {
                use om9_scene::scene::{PickIntent, PickKind};
                let scene = self.controller.scene().ok_or(Error::Missing("viewport scene"))?;
                let hits = scene.pick_kind_all(screen, &view.camera, viewport,
                    super::pick_tolerance(ui), PickIntent::Select, PickKind::Face)?;
                let hit = hits.iter().find(|hit| hit.path.is_empty() && hit.root == surface)
                    .ok_or(Error::Missing("select the spring surface"))?;
                hit.revalidate_in_scene(self.controller.coordinator(), Some(scene), &view.camera, viewport)?;
                let ray = view.camera.visible_ray(screen, viewport)?;
                self.controller.gem_springs_add_from_ray(ray, hit.world_point).map(|_| ())
            })());
        }
        if self.controller.gem_splop_manual() {
            return Some(view.camera.visible_ray(screen, viewport)
                .and_then(|ray| self.controller.gem_splop_click(ray)));
        }
        if self.controller.gem_surface_manual() {
            let snap = self.gem_surface_snap_point(view, viewport, pos);
            return Some(view.camera.visible_ray(screen, viewport)
                .and_then(|ray| self.controller.gem_surface_click(ray, snap)));
        }
        if self.controller.gem_loader_accepts_point() {
            return Some(view.camera.ray(screen, viewport).and_then(|ray| {
                let point = ray.intersect_plane(view.cplane)?.ok_or(Error::Missing("point on CPlane"))?;
                self.controller.gem_loader_point(point)
            }));
        }
        None
    }

    pub(super) fn gem_surface_snap_point(&self, view: &om9_scene::workspace::ViewState,
        viewport: Viewport, pos: egui::Pos2) -> Option<[f64; 3]> {
        let session = self.controller.gem_placement_session()?;
        if !session.surface_snap { return None; }
        let scene = self.controller.scene()?;
        let mut settings = self.snap_state.settings;
        settings.one_shot = None;
        let hits = om9_scene::osnap::candidates_in_plane(scene, &view.camera, viewport,
            [pos.x.into(), pos.y.into()], settings, None, view.cplane).ok()?;
        hits.into_iter().find(|candidate| matches!(candidate.kind,
            om9_scene::osnap::SnapKind::End | om9_scene::osnap::SnapKind::Mid |
            om9_scene::osnap::SnapKind::Point | om9_scene::osnap::SnapKind::Center))
            .and_then(|candidate| {
                let world = candidate.world;
                self.validate_snap_anchor(&Some(candidate)).ok().map(|()| world)
            })
    }

    pub(super) fn gem_placement_preview_ui(
        &self, ui: &egui::Ui, view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect,
        gpu_object_preview: bool,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        let color = egui::Color32::from_rgb(110, 235, 170);
        let project = |point| view.camera.project(point, viewport).ok().flatten()
            .map(|projected| egui::pos2(projected.screen[0] as f32, projected.screen[1] as f32));
        let draw_control_brep = |entity: &om9_core::model::Entity, placement: &Transform| {
            if !matches!(entity.geometry, Geometry::Brep(_) | Geometry::NativeBrep(_)) { return; }
            let Some(scene) = self.controller.scene() else { return };
            let Ok(inverse) = om9_core::top11::inverse_affine(entity.placement) else { return };
            let Ok(delta) = placement.compose(inverse) else { return };
            for object in scene.objects.iter().filter(|object| object.root == entity.id) {
                let Ok(transform) = delta.compose(object.transform) else { continue };
                let om9_scene::scene::RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else { continue };
                for edge in edges {
                    if let (Some(a), Some(b)) = (vertices.get(edge[0] as usize), vertices.get(edge[1] as usize))
                        && let (Some(a), Some(b)) = (transform.point(*a).ok().and_then(project), transform.point(*b).ok().and_then(project)) {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                    }
                }
            }
        };
        let draw_guides = |record: &om9_core::gem::GemRecord, placement: &Transform, flags: crate::session::gem_placement::GemGuideFlags| {
            let spec = &record.spec;
            let start = placement.point([0.0, 0.0, 0.0]).ok().and_then(project);
            for (enabled, end) in [
                (flags.culet, [0.0, 0.0, -spec.depth_mm()]),
                (flags.north, [0.0, spec.width_mm * 0.75, 0.0]),
            ] {
                if enabled && let (Some(start), Some(end)) = (start, placement.point(end).ok().and_then(project)) {
                    painter.arrow(start, end - start, egui::Stroke::new(1.5, color));
                }
            }
            if flags.information && let Some(start) = start {
                let base_carat = if flags.weight {
                    let key = format!("{:?}|{}|{:?}", record.spec, record.material, record.carat);
                    ui.ctx().data_mut(|data| {
                        let id = egui::Id::new("gem-guide-weight-cache");
                        let cache = data.get_temp_mut_or_default::<std::collections::HashMap<String, Option<f64>>>(id);
                        if let Some(value) = cache.get(&key) { *value } else {
                            let value = crate::session::gem_placement::gem_guide_base_carat(record);
                            if cache.len() >= 512 { cache.clear(); }
                            cache.insert(key, value);
                            value
                        }
                    })
                } else { None };
                let text = crate::session::gem_placement::gem_guide_information(record, placement, flags, base_carat);
                if !text.is_empty() {
                    let galley = painter.layout(text, egui::FontId::proportional(12.0), color, f32::INFINITY);
                    let position = start + egui::vec2(10.0, -galley.size().y - 8.0);
                    painter.rect_filled(egui::Rect::from_min_size(position, galley.size()).expand(3.0),
                        2.0, egui::Color32::from_black_alpha(210));
                    painter.galley(position, galley, color);
                }
            }
        };
        for (record, placement, flags) in self.controller.gem_guide_overlays() {
            draw_guides(&record, &placement, flags);
        }
        if let Some(edit) = self.controller.gem_edits_session()
            && edit.preview_sources_current(self.controller.document()) {
            for (stamp, placement) in edit.control_frames.iter().take(128) {
                let Ok(entity) = self.controller.document().resolve(stamp) else { continue };
                if let om9_core::geometry::Geometry::Mesh(mesh) = &entity.geometry {
                    for [a, b] in gem_preview_segments(mesh, placement, &view.camera, viewport) {
                        painter.line_segment([a, b], egui::Stroke::new(1.2, color));
                    }
                } else {
                    draw_control_brep(entity, placement);
                }
            }
            for (stamp, placement) in edit.control_prongs.iter().take(1024) {
                let Ok(entity) = self.controller.document().resolve(stamp) else { continue };
                let mesh = edit.control_prong_geometry.get(&stamp.object).or_else(|| match &entity.geometry {
                    om9_core::geometry::Geometry::Mesh(mesh) => Some(mesh), _ => None,
                });
                if let Some(mesh) = mesh {
                    for [a, b] in gem_preview_segments(mesh, placement, &view.camera, viewport) {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                    }
                } else {
                    draw_control_brep(entity, placement);
                }
            }
        }
        let Some(session) = self.controller.gem_placement_session() else { return; };
        if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti
            | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve)
            && !session.curve_preview_is_current(&self.controller) { return; }
        if session.tool == GemPlacementTool::OnSurface && !session.surface_preview_is_current(&self.controller) { return; }
        if matches!(session.tool, GemPlacementTool::Guides | GemPlacementTool::Profile)
            && !session.guide_preview_is_current(&self.controller) { return; }
        if session.tool == GemPlacementTool::Flow
            && (!session.conflicts.is_empty() || !session.flow_preview_is_current(&self.controller)) { return; }
        if session.tool == GemPlacementTool::Follow
            && (!session.conflicts.is_empty() || !session.curve_preview_is_current(&self.controller)) { return; }
        for (_, source, placement) in &session.flow_prongs {
            let Ok(entity) = self.controller.document().resolve(source) else { continue };
            if let Geometry::Mesh(mesh) = &entity.geometry {
                for [a, b] in gem_preview_segments(mesh, placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                }
            } else if matches!(&entity.geometry, Geometry::Brep(_) | Geometry::NativeBrep(_))
                && let Some(scene) = self.controller.scene()
                && let Ok(inverse) = om9_core::top11::inverse_affine(entity.placement)
                && let Ok(delta) = placement.compose(inverse) {
                // Scene buffers are display-only; commit keeps the original B-rep.
                for object in scene.objects.iter().filter(|object| object.root == source.object) {
                    let Ok(transform) = delta.compose(object.transform) else { continue; };
                    let om9_scene::scene::RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else { continue; };
                    for edge in edges {
                        if let (Some(a), Some(b)) = (vertices.get(edge[0] as usize), vertices.get(edge[1] as usize))
                            && let (Some(a), Some(b)) = (transform.point(*a).ok().and_then(project), transform.point(*b).ok().and_then(project)) {
                            painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                        }
                    }
                }
            }
        }
        for (source, placement) in &session.follow_pave_prongs {
            let Ok(entity) = self.controller.document().resolve(source) else { continue };
            let mesh = session.follow_pave_meshes.get(&source.object).or_else(|| match &entity.geometry {
                Geometry::Mesh(mesh) => Some(mesh), _ => None,
            });
            if let Some(mesh) = mesh {
                for [a, b] in gem_preview_segments(mesh, placement, &view.camera, viewport) {
                    painter.line_segment([a, b], egui::Stroke::new(1., color));
                }
            }
        }
        if session.tool == GemPlacementTool::Splop {
            for (placement, radius) in session.splop_reference_guides(self.controller.document()).take(128) {
                for axis in 0..3 {
                    let ring: Vec<_> = (0..=48).filter_map(|step| {
                        let (sin, cos) = (std::f64::consts::TAU * step as f64 / 48.).sin_cos();
                        let mut point = [0.; 3];
                        point[(axis + 1) % 3] = radius * cos;
                        point[(axis + 2) % 3] = radius * sin;
                        placement.point(point).ok().and_then(project)
                    }).collect();
                    if ring.len() == 49 { painter.add(egui::Shape::line(ring, egui::Stroke::new(1., color.gamma_multiply(0.55)))); }
                }
            }
        }
        if session.tool == GemPlacementTool::Guides {
            for point in &session.guide_points {
                if let Some(point) = project(*point) {
                    painter.circle_filled(point, 3.0, color);
                }
            }
            for (stamp, _, placement) in &session.guide_sources {
                let Some(record) = self.controller.gem_guide_record(stamp.object) else { continue };
                draw_guides(&record, placement, session.guide_flags_for(&self.controller, stamp.object));
            }
        }
        for (_, curve) in &session.guide_curves {
            if let om9_core::geometry::Curve::Line { start, end, .. } = curve
                && let (Some(a), Some(b)) = (project(*start), project(*end)) {
                painter.line_segment([a, b], egui::Stroke::new(1.0, color));
            }
            if let om9_core::geometry::Curve::Polycurve { segments, .. } = curve {
                for segment in segments {
                    if let om9_core::geometry::Curve::Line { start, end, .. } = segment
                        && let (Some(a), Some(b)) = (project(*start), project(*end))
                    {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                    }
                }
            }
        }
        for mesh in session.curve_prongs.iter().take(128) {
            for [a, b] in gem_preview_segments(mesh, &Transform::identity(), &view.camera, viewport) {
                painter.line_segment([a, b], egui::Stroke::new(1.0, egui::Color32::LIGHT_BLUE));
            }
        }
        let spacing_ring = |transform: &Transform, radius: f64| {
            let ring: Vec<_> = (0..=24).filter_map(|side| {
                let (sin, cos) = (std::f64::consts::TAU * side as f64 / 24.0).sin_cos();
                transform.point([radius * cos, radius * sin, 0.0]).ok().and_then(project)
            }).collect();
            if ring.len() == 25 {
                painter.add(egui::Shape::line(ring, egui::Stroke::new(1.0, color.gamma_multiply(0.6))));
            }
        };
        for (transform, size) in session.surface_reference_guides(&self.controller).take(128) {
            if let Ok(points) = crate::session::gem_placement::surface_reference_spacing_ring(transform, size, session.surface_spacing) {
                let ring: Vec<_> = points.into_iter().filter_map(project).collect();
                if ring.len() == 25 {
                    painter.add(egui::Shape::line(ring, egui::Stroke::new(1.0, color.gamma_multiply(0.6))));
                }
            }
        }
        if let Some(preview) = self.object_browser_preview.as_ref().filter(|preview|
            self.object_browser_open && preview.staged.is_current(self.controller.coordinator())) {
            if let Some(width) = preview.width
                && let Ok(browser_plans) = self.controller.gem_browser_plans(preview) {
                let detail_limit = pattern_detail_limit(preview.scene.objects.iter().filter(|object|
                    object.visible && preview.staged.roots().contains(&object.root)));
                for (index, station) in browser_plans.iter().flat_map(|plan| &plan.stations).enumerate() {
                    if index < detail_limit {
                        for (object, transform) in preview.placements(station, width).flatten() {
                            draw_pattern_occurrence(&painter, object, transform, &project, color);
                        }
                    } else if let Some(point) = project(station.point) {
                        painter.circle_filled(point, 2.0, color);
                    }
                }
            }
        } else if !session.curve_row.object_sources.is_empty() {
            if !gpu_object_preview && let Some(scene) = self.controller.scene() {
                let detail_limit = pattern_detail_limit(scene.objects.iter().filter(|object|
                    session.curve_row.object_sources.contains(&object.root)));
                for (index, station) in session.preview_stations().enumerate() {
                    if index < detail_limit {
                        for object in scene.objects.iter().filter(|object| session.curve_row.object_sources.contains(&object.root)) {
                            let Ok(transform) = crate::session::gem_placement::object_pattern_occurrence(station, session.curve_row.object_width, object.transform) else { continue; };
                            draw_pattern_occurrence(&painter, object, transform, &project, color);
                        }
                    } else if let Some(point) = project(station.point) {
                        painter.circle_filled(point, 2.0, color);
                    }
                }
            }
        } else {
        let mut cached_meshes: Vec<(&om9_core::gem::GemSpec, Option<om9_core::geometry::Mesh>)> = Vec::new();
        for (index, station) in session.preview_stations().enumerate() {
            let station_color = session.preview_material(index).and_then(material_color)
                .map(|rgba| egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]))
                .unwrap_or(color);
            if index < 128 {
                if let Some((id, scale)) = session.splop_preview_source(station)
                    && let Some(entity) = self.controller.document().entities.get(&id)
                    && matches!(entity.geometry, Geometry::Brep(_))
                    && let Some(scene) = self.controller.scene()
                    && let Ok(inverse) = om9_core::top11::inverse_affine(entity.placement)
                    && let Ok(frame) = Transform::scale([scale; 3]).and_then(|scale| station.transform.compose(scale))
                {
                    let mut painted = false;
                    for object in scene.objects.iter().filter(|object| object.root == id) {
                        let Ok(transform) = frame.compose(inverse).and_then(|value| value.compose(object.transform)) else { continue; };
                        let om9_scene::scene::RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else { continue; };
                        for edge in edges {
                            if let (Some(a), Some(b)) = (vertices.get(edge[0] as usize), vertices.get(edge[1] as usize))
                                && let (Some(a), Some(b)) = (transform.point(*a).ok().and_then(project), transform.point(*b).ok().and_then(project)) {
                                painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                                painted = true;
                            }
                        }
                    }
                    if painted { continue; }
                }
                if let Some(mesh) = session.preview_mesh_for_station(station) {
                    for [a, b] in gem_preview_segments(mesh, &station.transform, &view.camera, viewport) {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, station_color));
                    }
                    continue;
                }
                if session.tool == GemPlacementTool::Flow
                    && let Some((id, _)) = session.splop_preview_source(station)
                    && let Some(entity) = self.controller.document().entities.get(&id)
                    && let Geometry::Mesh(mesh) = &entity.geometry {
                    for [a, b] in gem_preview_segments(mesh, &station.transform, &view.camera, viewport) {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, color));
                    }
                    continue;
                }
                let mesh_index = if let Some(index) = cached_meshes.iter().position(|(spec, _)| *spec == &station.spec) {
                    index
                } else {
                    let mesh = if session.previews_spheres() {
                        om9_core::settings::sphere([0.; 3], station.spec.length_mm, 24).ok()
                    } else { build_mesh(&station.spec).ok().map(|gem| gem.mesh) };
                    if cached_meshes.len() == 16 { cached_meshes.remove(0); }
                    cached_meshes.push((&station.spec, mesh));
                    cached_meshes.len() - 1
                };
                if let Some(mesh) = &cached_meshes[mesh_index].1 {
                    for [a, b] in gem_preview_segments(mesh, &station.transform, &view.camera, viewport) {
                        painter.line_segment([a, b], egui::Stroke::new(1.0, station_color));
                    }
                }
            } else if let Some(point) = project(station.point) {
                painter.circle_filled(point, 2.0, station_color);
            }
            if index < 128 && session.surface_spacing > 0.0 && session.tool == crate::session::gem_placement::GemPlacementTool::OnSurface {
                let radius = (station.spec.length_mm + session.surface_spacing) * 0.5;
                spacing_ring(&station.transform, radius);
            }
        }
        }
        // Live viewport HUD for curve / surface placement tools.
        let mut hud_lines = Vec::new();
        match session.tool {
            GemPlacementTool::OnCurve
            | GemPlacementTool::OnCurveAdvanced
            | GemPlacementTool::OnCurveMulti
            | GemPlacementTool::CountOnCurve
            | GemPlacementTool::ListOnCurve => {
                let count: usize = session.plans.iter().map(|p| p.stations.len()).sum();
                if count > 0 {
                    let total_cts: f64 = session
                        .plans
                        .iter()
                        .flat_map(|p| &p.stations)
                        .map(|s| estimate_carats(&s.spec))
                        .sum();
                    let min_sz = session
                        .plans
                        .iter()
                        .flat_map(|p| &p.stations)
                        .map(|s| s.spec.length_mm)
                        .fold(f64::INFINITY, f64::min);
                    let max_sz = session
                        .plans
                        .iter()
                        .flat_map(|p| &p.stations)
                        .map(|s| s.spec.length_mm)
                        .fold(0.0_f64, f64::max);
                    let gap = if matches!(
                        session.tool,
                        GemPlacementTool::OnCurve
                            | GemPlacementTool::OnCurveAdvanced
                            | GemPlacementTool::OnCurveMulti
                    ) {
                        session.curve_row.gap
                    } else {
                        session.gap_mm
                    };
                    hud_lines.push(format!("{count} gems · {total_cts:.2} Cts"));
                    if (max_sz - min_sz).abs() > 0.01 {
                        hud_lines.push(format!("{min_sz:.2}–{max_sz:.2} mm · gap {gap:.2} mm"));
                    } else {
                        hud_lines.push(format!("{min_sz:.2} mm · gap {gap:.2} mm"));
                    }
                }
            }
            GemPlacementTool::OnSurface => {
                let cts = estimate_carats(&session.spec);
                hud_lines.push(format!(
                    "{:.2} mm ({cts:.2} Cts) · {} placed",
                    session.spec.length_mm,
                    session.surface_stations.len()
                ));
                hud_lines.push(format!(
                    "Angle {:.1}° · Z {:.2} mm · Space {:.2} mm",
                    session.surface_params.rotation_deg,
                    session.surface_params.z_offset_mm,
                    session.surface_spacing
                ));
            }
            _ => {}
        }
        paint_viewport_hud(ui, rect, &hud_lines);
    }

    pub(super) fn gem_profile_handles_ui(&mut self, ui: &mut egui::Ui, response: &egui::Response,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect,
        allow_start: bool) {
        let Some(session) = self.controller.gem_placement_session().cloned() else { return };
        if session.tool != GemPlacementTool::Profile || session.builder_pick.is_some() { return; }
        if !session.profile_editing {
            let Ok(frame) = session.profile_frame() else { return };
            let Ok(origin) = frame.point([0., 0., 0.]) else { return };
            let m = frame.0;
            let x = [m[0][0], m[1][0], m[2][0]];
            let y = [m[0][1], m[1][1], m[2][1]];
            let z = [m[0][2], m[1][2], m[2][2]];
            let radius = session
                .guide_sources
                .first()
                .map_or(3.0, |(_, spec, _)| spec.length_mm.max(spec.width_mm) * 0.5)
                .max(1.0);
            let project = |point| {
                view.camera
                    .project(point, viewport)
                    .ok()
                    .flatten()
                    .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32))
            };
            let mut option = None;
            if let Some(value) = count_linear_handle(
                ui,
                view.id,
                "Width",
                origin,
                x,
                (radius * session.profile_size[0]).max(0.4),
                session.profile_size[0],
                1.0 / radius,
                egui::Color32::from_rgb(255, 130, 190),
                &project,
                rect,
            ) {
                option = Some(value);
            }
            if let Some(value) = count_linear_handle(
                ui,
                view.id,
                "Height",
                origin,
                y,
                (radius * session.profile_size[1]).max(0.4),
                session.profile_size[1],
                1.0 / radius,
                egui::Color32::from_rgb(110, 225, 150),
                &project,
                rect,
            ) {
                option = Some(value);
            }
            if let Some(value) = count_linear_handle(
                ui,
                view.id,
                "ZOffset",
                origin,
                z,
                radius * 0.75,
                session.profile_offset[2],
                1.0,
                egui::Color32::from_rgb(110, 165, 255),
                &project,
                rect,
            ) {
                option = Some(value);
            }
            if let Some(value) = count_angular_handle(
                ui,
                view.id,
                "Roll",
                origin,
                x,
                y,
                radius * 1.45,
                session.profile_rotation[2],
                0.35,
                &project,
                rect,
            ) {
                option = Some(value);
            }
            paint_viewport_hud(
                ui,
                rect,
                &[format!(
                    "Profile · W×H {:.2}×{:.2} · Z {:.2} mm · Roll {:.1}°",
                    session.profile_size[0],
                    session.profile_size[1],
                    session.profile_offset[2],
                    session.profile_rotation[2]
                )],
            );
            if let Some(option) = option {
                let result = self.controller.submit(&option);
                self.feedback(result);
                ui.ctx().request_repaint();
            }
            return;
        }
        let Some((_, curve)) = session.guide_curves.first() else { return };
        let Ok(grips) = om9_core::curve_ops::curve_grips(curve, 1e-9, self.controller.coordinator().limits()) else { return };
        let Ok(frame) = session.profile_frame() else { return };
        let (Ok(origin), Ok(x), Ok(y)) = (frame.point([0., 0., 0.]), frame.point([1., 0., 0.]), frame.point([0., 1., 0.])) else { return };
        let Ok(plane) = om9_scene::camera::CPlane::from_three_points(origin, x, y) else { return };
        let painter = ui.painter().with_clip_rect(rect);
        let mut projected_points = Vec::new();
        for (index, point) in grips.edit_points.iter().enumerate().step_by(2) {
            let Ok(Some(projected)) = view.camera.project(*point, viewport) else { continue };
            let pos = egui::pos2(projected.screen[0] as f32, projected.screen[1] as f32);
            if !rect.contains(pos) { continue; }
            projected_points.push((index, pos));
        }
        // Closely spaced vertices remain individually selectable; suppress
        // overlapping dots at low zoom and reveal the nearest one on hover.
        let hover = ui.input(|input| input.pointer.hover_pos()).filter(|pos| response.hovered() && rect.contains(*pos));
        let nearest = hover.and_then(|hover| projected_points.iter()
            .map(|(index, pos)| (*index, hover.distance(*pos)))
            .filter(|(_, distance)| *distance <= 7.)
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(index, _)| index));
        let mut visible = Vec::<egui::Pos2>::new();
        for (index, pos) in &projected_points {
            if Some(*index) != nearest && visible.iter().any(|other| other.distance(*pos) < 10.) { continue; }
            visible.push(*pos);
            painter.circle_filled(*pos, 4., if Some(*index) == nearest { egui::Color32::WHITE } else { super::theme::TITLE });
            painter.circle_stroke(*pos, 4., egui::Stroke::new(1., egui::Color32::BLACK));
        }
        let drag_id = ui.id().with(("profile-edit-drag", view.id as u8));
        let (pressed, released, down, origin, pointer) = ui.input(|input| (
            input.pointer.button_pressed(egui::PointerButton::Primary),
            input.pointer.button_released(egui::PointerButton::Primary), input.pointer.primary_down(),
            input.pointer.press_origin(), input.pointer.latest_pos()));
        if pressed {
            ui.data_mut(|data| data.remove::<(usize, om9_scene::camera::Camera, egui::Pos2)>(drag_id));
            if allow_start && response.hovered() && let Some(origin) = origin
                && let Some((index, _)) = projected_points.iter()
                    .map(|(index, pos)| (*index, origin.distance(*pos)))
                    .filter(|(_, distance)| *distance <= 7.)
                    .min_by(|a, b| a.1.total_cmp(&b.1)) {
                ui.data_mut(|data| data.insert_temp(drag_id, (index, view.camera.clone(), origin)));
            }
        }
        let drag = ui.data(|data| data.get_temp::<(usize, om9_scene::camera::Camera, egui::Pos2)>(drag_id));
        let edit = drag.and_then(|(index, camera, origin)| {
            let pointer = pointer?;
            if !(down || released) || camera != view.camera || pointer.distance(origin) < 3. { return None; }
            let ray = view.camera.ray([pointer.x as f64, pointer.y as f64], viewport).ok()?;
            Some((index, ray.intersect_plane(plane).ok()??))
        });
        if released { ui.data_mut(|data| data.remove::<(usize, om9_scene::camera::Camera, egui::Pos2)>(drag_id)); }
        if let Some((index, point)) = edit {
            if let Err(error) = self.controller.gem_profile_move_edit_point(index, point) { self.status.error(&error.to_string()); }
            ui.ctx().request_repaint();
        }
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_gem_profile_handles_ui(&mut self, ui: &mut egui::Ui,
        response: &egui::Response, view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect, allow_start: bool) {
        self.gem_profile_handles_ui(ui, response, view, viewport, rect, allow_start);
    }

    pub(super) fn gem_positioner_handles_ui(&mut self, ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        let Some(session) = self.controller.gem_session() else { return; };
        if session.tool != GemTool::Positioner || self.controller.gem_world_preview().is_none() { return; }
        let origin = std::array::from_fn(|axis| session.origin[axis] + session.moved[axis]);
        let radius = (session.dimensions[0].max(session.dimensions[1]) * session.scale * 0.75).max(1.);
        let Ok(basis) = self.controller.gem_positioner_axes(session) else { return; };
        let oriented = |rotation: [f64; 3]| -> Option<[[f64; 3]; 3]> {
            let matrix = om9_core::gem::GemInstance::transform([0.; 3], rotation, 1.).ok()?.0;
            Some(std::array::from_fn(|column| std::array::from_fn(|row|
                (0..3).map(|i| basis[i][row] * matrix[i][column]).sum())))
        };
        let Some(axes) = oriented(session.rotation_deg) else { return; };
        let colors = [egui::Color32::from_rgb(255, 110, 110), egui::Color32::from_rgb(110, 225, 150),
            egui::Color32::from_rgb(110, 165, 255)];
        let move_keys = ["PositionerMoveX", "PositionerMoveY", "PositionerMoveZ"];
        let rotate_keys = ["PositionerRotateX", "PositionerRotateY", "PositionerRotateZ"];
        let project = |point| view.camera.project(point, viewport).ok().flatten()
            .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
        if let Some(center) = project(origin) {
            let plus = center + egui::vec2(23., -23.);
            if rect.contains(plus) {
                let area = egui::Rect::from_center_size(plus, egui::Vec2::splat(18.));
                let response = ui.interact(area, ui.id().with(("positioner-add", view_id as u8)), egui::Sense::click())
                    .on_hover_text("Add a copy");
                let painter = ui.painter().with_clip_rect(rect);
                painter.circle_filled(plus, 8., egui::Color32::from_rgb(45, 105, 165));
                painter.text(plus, egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(15.), egui::Color32::WHITE);
                #[cfg(any(test, feature = "test-fixtures"))]
                ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("positioner-add-rect", view_id as u8)), response.rect));
                if response.clicked() {
                    let result = self.controller.gem_positioner_add_copy();
                    self.feedback(result);
                    ui.ctx().request_repaint();
                    return;
                }
            }
        }
        let mut change = None;
        for axis in 0..3 {
            if let Some(value) = count_linear_handle(ui, view_id, move_keys[axis], origin, axes[axis], radius,
                (0..3).map(|i| session.moved[i] * axes[axis][i]).sum(), 1., colors[axis], &project, rect) { change = Some((0, axis, value)); }
            // Rz·Ry·Rx: each Euler control rotates about the axes established
            // by the rotations to its left in that composition.
            let rotation = match axis {
                0 => [0., session.rotation_deg[1], session.rotation_deg[2]],
                1 => [0., 0., session.rotation_deg[2]],
                _ => [0.; 3],
            };
            let Some(ring_axes) = oriented(rotation) else { return; };
            if let Some(value) = count_angular_handle(ui, view_id, rotate_keys[axis], origin,
                ring_axes[(axis + 1) % 3], ring_axes[(axis + 2) % 3], radius * 1.8,
                session.rotation_deg[axis], 0.65 + axis as f64 * 0.7, &project, rect) { change = Some((1, axis, value)); }
        }
        let diagonal = std::f64::consts::FRAC_1_SQRT_2;
        let scale_axis = std::array::from_fn(|i| (axes[0][i] + axes[1][i]) * diagonal);
        if let Some(value) = count_linear_handle(ui, view_id, "PositionerScale", origin, scale_axis, radius * 1.55,
            session.scale, 1. / radius, egui::Color32::WHITE, &project, rect) { change = Some((2, 0, value)); }
        if let Some((kind, axis, value)) = change
            && let Some(number) = value.split_once('=').and_then(|(_, value)| value.parse::<f64>().ok()) {
            let shift = ui.input(|input| input.modifiers.shift);
            let option = match kind {
                0 => {
                    let mut moved = session.moved;
                    let id = ui.id().with(("gem-count-handle", view_id as u8, move_keys[axis])).with("drag-origin");
                    let current: f64 = (0..3).map(|i| moved[i] * axes[axis][i]).sum();
                    let initial = ui.data(|data| data.get_temp::<(egui::Pos2, f64, egui::Vec2)>(id)).map(|entry| entry.1).unwrap_or(current);
                    let next = if shift { initial + ((number - initial) * 10.).round() / 10. } else { number };
                    for i in 0..3 { moved[i] += axes[axis][i] * (next - current); }
                    format!("Move={},{},{}", moved[0], moved[1], moved[2])
                }
                1 => {
                    let mut rotation = session.rotation_deg;
                    let id = ui.id().with(("gem-count-angle", view_id as u8, rotate_keys[axis])).with("drag-origin");
                    let initial = ui.data(|data| data.get_temp::<(f64, f64, egui::Pos2, egui::Vec2, egui::Vec2)>(id)).map(|entry| entry.0).unwrap_or(rotation[axis]);
                    rotation[axis] = if shift { initial + ((number - initial) / 5.).round() * 5. } else { number };
                    format!("Rotate={},{},{}", rotation[0], rotation[1], rotation[2])
                }
                _ => format!("Scale={}", number.max(0.01)),
            };
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
        // Live MSR HUD: carats, dimensions, and active transform deltas.
        if let Some(session) = self.controller.gem_session()
            && let Ok(spec) = session.spec()
        {
            let scaled_l = spec.length_mm * session.scale;
            let scaled_w = spec.width_mm * session.scale;
            let cts = estimate_carats(&spec) * session.scale.powi(3) * session.positioner_targets.len().max(1) as f64;
            paint_viewport_hud(
                ui,
                rect,
                &[
                    format!("{cts:.2} Cts · {scaled_l:.2}×{scaled_w:.2} mm (×{:.2})", session.scale),
                    format!(
                        "Move ({:.2}, {:.2}, {:.2}) · Rot ({:.1}°, {:.1}°, {:.1}°)",
                        session.moved[0],
                        session.moved[1],
                        session.moved[2],
                        session.rotation_deg[0],
                        session.rotation_deg[1],
                        session.rotation_deg[2],
                    ),
                ],
            );
        }
    }

    /// 3D Viewport Control Handles (VCH) and live HUD for Emerald & Baguette builders.
    pub(super) fn gem_builder_handles_ui(
        &mut self,
        ui: &mut egui::Ui,
        view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState,
        viewport: Viewport,
        rect: egui::Rect,
    ) {
        use crate::session::gem::GemBuilderMode;
        let Some(session) = self.controller.gem_session().cloned() else {
            return;
        };
        if !matches!(session.tool, GemTool::Emerald | GemTool::Baguette) {
            return;
        }
        let Some(preview) = self.controller.gem_world_preview() else {
            return;
        };
        let m = preview.placement.0;
        let origin = [m[0][3], m[1][3], m[2][3]];
        let axes = [
            [m[0][0], m[1][0], m[2][0]],
            [m[0][1], m[1][1], m[2][1]],
            [m[0][2], m[1][2], m[2][2]],
        ];
        let project = |point| {
            view.camera
                .project(point, viewport)
                .ok()
                .flatten()
                .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32))
        };
        let pink = egui::Color32::from_rgb(255, 130, 190);
        let colors = [
            egui::Color32::from_rgb(255, 110, 110),
            egui::Color32::from_rgb(110, 225, 150),
            egui::Color32::from_rgb(110, 165, 255),
        ];
        let mut option = None;
        match session.builder_mode {
            GemBuilderMode::Size => {
                let half_l = session.dimensions[0] * 0.5;
                let half_w = session.dimensions[1] * 0.5;
                if let Some(val) = count_linear_handle(
                    ui, view_id, "Length", origin, axes[0], half_l, session.dimensions[0], 2.0, pink, &project, rect,
                ) {
                    option = Some(val);
                }
                if session.tool == GemTool::Baguette {
                    let bottom_anchor = std::array::from_fn(|i| origin[i] - axes[0][i] * half_l);
                    let top_anchor = std::array::from_fn(|i| origin[i] + axes[0][i] * half_l);
                    if let Some(val) = count_linear_handle(
                        ui, view_id, "WidthBottom", bottom_anchor, axes[1], half_w, session.dimensions[1], 2.0,
                        egui::Color32::from_rgb(120, 210, 255), &project, rect,
                    ) {
                        option = Some(val);
                    }
                    if let Some(val) = count_linear_handle(
                        ui, view_id, "WidthTop", top_anchor, axes[1], session.baguette_width_top_mm * 0.5,
                        session.baguette_width_top_mm, 2.0, egui::Color32::from_rgb(255, 210, 110), &project, rect,
                    ) {
                        option = Some(val);
                    }
                } else if let Some(val) = count_linear_handle(
                    ui, view_id, "Width", origin, axes[1], half_w, session.dimensions[1], 2.0,
                    egui::Color32::from_rgb(120, 210, 255), &project, rect,
                ) {
                    option = Some(val);
                }
                if let Some(val) = count_linear_handle(
                    ui, view_id, "Depth", origin, axes[2], session.dimensions[2] * 0.5, session.dimensions[2], 2.0,
                    egui::Color32::from_rgb(255, 110, 110), &project, rect,
                ) {
                    option = Some(val);
                }
            }
            GemBuilderMode::Move => {
                let radius = (session.dimensions[0].max(session.dimensions[1]) * 0.75).max(1.0);
                let keys = ["BuilderMoveX", "BuilderMoveY", "BuilderMoveZ"];
                let world_axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
                for axis in 0..3 {
                    if let Some(val) = count_linear_handle(
                        ui, view_id, keys[axis], origin, world_axes[axis], radius, session.moved[axis], 1.0,
                        colors[axis], &project, rect,
                    ) && let Some(num) = val.split_once('=').and_then(|(_, v)| v.parse::<f64>().ok())
                    {
                        let mut moved = session.moved;
                        moved[axis] = num;
                        option = Some(format!("Move={},{},{}", moved[0], moved[1], moved[2]));
                    }
                }
            }
            GemBuilderMode::Rotate => {
                let radius = (session.dimensions[0].max(session.dimensions[1]) * 0.9).max(1.5);
                let keys = ["BuilderRotX", "BuilderRotY", "BuilderRotZ"];
                let world_axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
                for axis in 0..3 {
                    if let Some(val) = count_angular_handle(
                        ui, view_id, keys[axis], origin, world_axes[(axis + 1) % 3], world_axes[(axis + 2) % 3],
                        radius, session.rotation_deg[axis], 0.4 + axis as f64 * 0.7, &project, rect,
                    ) && let Some(num) = val.split_once('=').and_then(|(_, v)| v.parse::<f64>().ok())
                    {
                        let mut rot = session.rotation_deg;
                        rot[axis] = num;
                        option = Some(format!("Rotate={},{},{}", rot[0], rot[1], rot[2]));
                    }
                }
            }
        }
        if let Ok(spec) = session.spec() {
            let cts = estimate_carats(&spec);
            let mut lines = vec![if session.tool == GemTool::Baguette {
                format!(
                    "Baguette · {cts:.2} Cts · L {:.2} · W {:.2}/{:.2} · D {:.2} mm",
                    session.dimensions[0], session.dimensions[1], session.baguette_width_top_mm, session.dimensions[2]
                )
            } else {
                format!(
                    "Emerald · {cts:.2} Cts · {:.2}×{:.2}×{:.2} mm",
                    session.dimensions[0], session.dimensions[1], session.dimensions[2]
                )
            }];
            if session.moved.iter().any(|v| v.abs() > 1e-4) || session.rotation_deg.iter().any(|v| v.abs() > 1e-4) {
                lines.push(format!(
                    "Move ({:.2},{:.2},{:.2}) · Rot ({:.1}°,{:.1}°,{:.1}°)",
                    session.moved[0], session.moved[1], session.moved[2],
                    session.rotation_deg[0], session.rotation_deg[1], session.rotation_deg[2]
                ));
            }
            paint_viewport_hud(ui, rect, &lines);
        }
        if let Some(option) = option {
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn gem_curve_handles_ui(
        &mut self, ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect,
    ) {
        use crate::session::gem_placement::GemPlacementTool;
        let Some(session) = self.controller.gem_placement_session() else { return; };
        if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti
            | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve | GemPlacementTool::OnSurface)
            && !session.curve_preview_is_current(&self.controller) { return; }
        if session.tool == GemPlacementTool::Splop {
            self.gem_splop_handles_ui(ui, view_id, view, viewport, rect);
            return;
        }
        if matches!(session.tool, GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) {
            self.gem_count_handles_ui(ui, view_id, view, viewport, rect);
            return;
        }
        if !matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) || session.builder_pick.is_some() { return; }
        let advanced = matches!(session.tool, GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti);
        let Some(plan) = session.plans.first() else { return; };
        let Some((_, curve)) = session.curves.first() else { return; };
        use om9_core::curve_ops::{length_between, parameter_at_length, point_at};
        let limits = self.controller.coordinator().limits();
        let project = |point| view.camera.project(point, viewport).ok().flatten()
            .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
        let mut option = None;
        for (index, name, color) in [
            (0, "Start", egui::Color32::from_rgb(184, 230, 255)),
            (1, "End", egui::Color32::from_rgb(194, 237, 199)),
        ] {
            if advanced && session.curve_row.close && index == 1 { continue; }
            let arc = if advanced { plan.total_length_mm * if index == 0 { session.curve_row.start } else { session.curve_row.end } / 100.0 } else { plan.range[index] };
            let Some(handle) = parameter_at_length(curve, arc, limits).ok()
                .and_then(|parameter| point_at(curve, parameter, limits).ok()).and_then(project)
                .filter(|position| rect.contains(*position))
            else { continue; };
            let response = ui.interact(egui::Rect::from_center_size(handle, egui::Vec2::splat(14.0)),
                ui.id().with(("gem-row-limit", view_id as u8, index)), egui::Sense::drag());
            #[cfg(test)]
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-row-limit-rect", view_id as u8, index)), response.rect));
            ui.painter().with_clip_rect(rect).circle_filled(handle, 4.5, color);
            ui.painter().with_clip_rect(rect).circle_stroke(handle, 6.0,
                egui::Stroke::new(1.0, egui::Color32::BLACK));
            if response.dragged() && let Some(pointer) = response.interact_pointer_pos() {
                let screen_error = |fraction| point_at(curve, fraction, limits).ok()
                    .and_then(project).map_or(f32::INFINITY, |p| p.distance_sq(pointer));
                let Some(sample) = (0..=64).map(|step| step as f64 / 64.0)
                    .min_by(|&a, &b| screen_error(a).total_cmp(&screen_error(b)))
                else { continue; };
                let mut lo = (sample - 1.0 / 64.0).max(0.0);
                let mut hi = (sample + 1.0 / 64.0).min(1.0);
                for _ in 0..14 {
                    let left = (2.0 * lo + hi) / 3.0;
                    let right = (lo + 2.0 * hi) / 3.0;
                    if screen_error(left) < screen_error(right) { hi = right; } else { lo = left; }
                }
                if let Ok(arc) = length_between(curve, 0.0, (lo + hi) * 0.5, limits) {
                    let percent = (100.0 * arc / plan.total_length_mm).clamp(0.0, 100.0);
                    option = Some(format!("{name}={percent}"));
                }
            }
        }
        if let Some(option) = option {
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
        self.gem_count_handles_ui(ui, view_id, view, viewport, rect);
    }

    fn gem_splop_handles_ui(&mut self, ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect) {
        let Some(session) = self.controller.gem_placement_session() else { return; };
        if session.tool != GemPlacementTool::Splop || session.splop_source_count() != 1 || session.builder_pick.is_some() { return; }
        let Some((frame, radius)) = session.splop_reference_guides(self.controller.document()).next() else { return; };
        let Ok(origin) = frame.point([0.; 3]) else { return; };
        let project = |point| view.camera.project(point, viewport).ok().flatten()
            .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
        let mut option = None;
        for (axis, key, color) in [(0, "CenterX", egui::Color32::from_rgb(255, 110, 110)),
            (1, "CenterY", egui::Color32::from_rgb(110, 225, 140)),
            (2, "CenterZ", egui::Color32::from_rgb(100, 165, 255))] {
            let direction = [frame.0[0][axis], frame.0[1][axis], frame.0[2][axis]];
            if let Some(value) = count_linear_handle(ui, view_id, key, origin, direction, radius * 1.35,
                session.splop_center_offset[axis], 1., color, &project, rect) { option = Some(value); }
        }
        let x = [frame.0[0][0], frame.0[1][0], frame.0[2][0]];
        if let Some(value) = count_linear_handle(ui, view_id, "ReferenceRadius", origin, x, radius * 2.,
            session.splop_radii[0], 1., egui::Color32::YELLOW, &project, rect) { option = Some(value); }
        if let Some(station) = session.preview_stations().next() {
            let m = station.transform.0;
            let x = [m[0][0], m[1][0], m[2][0]];
            let factor = session.splop_radii[1] / session.splop_radii[0];
            let center = std::array::from_fn(|row| station.point[row] + (0..3)
                .map(|axis| m[row][axis] * session.splop_center_offset[axis] * factor).sum::<f64>());
            if let Some(value) = count_linear_handle(ui, view_id, "TargetRadius", center, x, session.splop_radii[1] * 1.8,
                session.splop_radii[1], 1., egui::Color32::from_rgb(255, 190, 90), &project, rect) { option = Some(value); }
        }
        if let Some(option) = option {
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
    }

    fn gem_count_handles_ui(
        &mut self, ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId,
        view: &om9_scene::workspace::ViewState, viewport: Viewport, rect: egui::Rect,
    ) {
        use om9_core::curve_ops::{length_between, point_at};
        let Some(session) = self.controller.gem_placement_session() else { return; };
        if session.builder_pick.is_some() || (session.tool == GemPlacementTool::CountOnCurve && session.count.is_none()) { return; }
        let (Some(plan), Some((_, curve))) = (session.plans.first(), session.curves.first()) else { return; };
        let Some(first) = plan.stations.first() else { return; };
        let limits = self.controller.coordinator().limits();
        let project = |point| view.camera.project(point, viewport).ok().flatten()
            .map(|p| egui::pos2(p.screen[0] as f32, p.screen[1] as f32));
        let mut option = None;
        let multi = session.tool == GemPlacementTool::OnCurveMulti;
        let basic = session.tool == GemPlacementTool::OnCurve;
        if !matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) && let Some(handle) = point_at(curve, first.fraction, limits).ok().and_then(project).filter(|p| rect.contains(*p)) {
            let id = ui.id().with(("gem-count-position", view_id as u8));
            let response = ui.interact(egui::Rect::from_center_size(handle, egui::Vec2::splat(16.0)), id, egui::Sense::drag());
            let painter = ui.painter().with_clip_rect(rect);
            painter.circle_filled(handle, 5.0, egui::Color32::WHITE);
            painter.circle_stroke(handle, 6.5, egui::Stroke::new(1.0, egui::Color32::BLACK));
            #[cfg(test)]
            ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-count-position-rect", view_id as u8)), response.rect));
            if response.dragged() && let Some(pointer) = response.interact_pointer_pos() {
                let error = |fraction| point_at(curve, fraction, limits).ok().and_then(project)
                    .map_or(f32::INFINITY, |p| p.distance_sq(pointer));
                if let Some(sample) = (0..=64).map(|step| step as f64 / 64.0)
                    .min_by(|&a, &b| error(a).total_cmp(&error(b))) {
                    let mut lo = (sample - 1.0 / 64.0).max(0.0);
                    let mut hi = (sample + 1.0 / 64.0).min(1.0);
                    for _ in 0..14 {
                        let a = (2.0 * lo + hi) / 3.0;
                        let b = (lo + 2.0 * hi) / 3.0;
                        if error(a) < error(b) { hi = b; } else { lo = a; }
                    }
                    if let Ok(arc) = length_between(curve, 0.0, (lo + hi) * 0.5, limits) {
                        option = Some(format!("Position={}", (100.0 * arc / plan.total_length_mm).clamp(0.0, 100.0)));
                    }
                }
            }
        }
        let m = first.transform.0;
        let x = [m[0][0], m[1][0], m[2][0]];
        let y = [m[0][1], m[1][1], m[2][1]];
        let z = [m[0][2], m[1][2], m[2][2]];
        let (sr, cr) = first.spin_deg.to_radians().sin_cos();
        let (st, ct) = session.count_tilt_deg.to_radians().sin_cos();
        let base_y: [f64; 3] = std::array::from_fn(|i| ct * (sr * x[i] + cr * y[i]) - st * z[i]);
        let base_z: [f64; 3] = std::array::from_fn(|i| st * (sr * x[i] + cr * y[i]) + ct * z[i]);
        let radius = first.spec.length_mm * 0.5;
        if matches!(session.tool, GemPlacementTool::CountOnCurve | GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti)
            && let Some(value) = count_linear_handle(ui, view_id, "Size", first.point, x, radius, session.spec.length_mm,
                2.0, egui::Color32::from_rgb(80, 165, 255), &project, rect) { option = Some(value); }
        if !multi && !basic && let Some(value) = count_linear_handle(ui, view_id, "YOffset", first.point, base_y, radius * 0.55,
            session.count_start_y, 1.0, egui::Color32::YELLOW, &project, rect) { option = Some(value); }
        if let Some(value) = count_linear_handle(ui, view_id, "ZOffset", first.point, base_z, radius * 0.55,
            session.params.z_offset_mm, 1.0, egui::Color32::from_rgb(255, 100, 100), &project, rect) { option = Some(value); }
        if let Some(value) = count_angular_handle(ui, view_id, "Roll", first.point, x, y, radius * 1.6,
            session.params.rotation_deg, 0.65, &project, rect) { option = Some(value); }
        let tilted_y: [f64; 3] = std::array::from_fn(|i| sr * x[i] + cr * y[i]);
        if !multi && !basic && let Some(value) = count_angular_handle(ui, view_id, "Tilt", first.point, tilted_y, z, radius * 1.9,
            session.count_tilt_deg, -0.65, &project, rect) { option = Some(value); }
        if let Some(second) = plan.stations.get(1) {
            let middle = std::array::from_fn(|i| (first.point[i] + second.point[i]) * 0.5);
            let direction = if session.list_reverse { first.tangent.map(|v| -v) } else { first.tangent };
            if let Some(value) = count_linear_handle(ui, view_id, "Spacing", middle, direction, 0.0,
                if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) { session.curve_row.gap } else { session.gap_mm }, 1.0, egui::Color32::from_rgb(200, 140, 255), &project, rect) { option = Some(value); }
        }
        if multi && let Some(other) = session.plans.get(1).and_then(|row| row.stations.first()) {
            let separation: [f64; 3] = std::array::from_fn(|axis| other.point[axis] - first.point[axis]);
            let along = (0..3).map(|axis| separation[axis] * first.tangent[axis]).sum::<f64>();
            let delta: [f64; 3] = std::array::from_fn(|axis| separation[axis] - along * first.tangent[axis]);
            let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
            if length > 1e-9 {
                let direction = delta.map(|v| v / length);
                let middle = std::array::from_fn(|axis| (first.point[axis] + other.point[axis]) * 0.5);
                if let Some(value) = count_linear_handle(ui, view_id, "RowSpacing", middle, direction, 0.0,
                    session.multi_row_spacing, 1.0, egui::Color32::from_rgb(255, 195, 80), &project, rect) { option = Some(value); }
            }
        }
        let end_station = if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) && session.curve_row.mirror {
            plan.stations.get((plan.stations.len().saturating_sub(1)) / 2)
        } else { plan.stations.last() };
        if let Some(end) = &session.end_spec && let Some(last) = end_station && last.index > 0 {
            let m = last.transform.0;
            let axis = [m[0][0], m[1][0], m[2][0]];
            let requested = if session.tool == GemPlacementTool::ListOnCurve { session.list_specs.len() } else { session.count.unwrap_or(plan.stations.len()) };
            let fraction = if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti) && session.curve_row.mirror { 1.0 } else { last.index as f64 / requested.saturating_sub(1).max(1) as f64 };
            if let Some(value) = count_linear_handle(ui, view_id, "EndSize", last.point, axis, last.spec.length_mm * 0.5,
                end.length_mm, 2.0 / fraction, egui::Color32::from_rgb(80, 165, 255), &project, rect) { option = Some(value); }
        }
        if let Some(last) = end_station && last.index > 0 {
            let m = last.transform.0;
            let x = [m[0][0], m[1][0], m[2][0]];
            let y = [m[0][1], m[1][1], m[2][1]];
            let z = [m[0][2], m[1][2], m[2][2]];
            let (sr, cr) = last.spin_deg.to_radians().sin_cos();
            let end_y: [f64; 3] = std::array::from_fn(|i| ct * (sr * x[i] + cr * y[i]) - st * z[i]);
            let end_z: [f64; 3] = std::array::from_fn(|i| st * (sr * x[i] + cr * y[i]) + ct * z[i]);
            let requested = if session.tool == GemPlacementTool::ListOnCurve { session.list_specs.len() } else { session.count.unwrap_or(plan.stations.len()) };
            let fraction = if session.tool == GemPlacementTool::OnCurveAdvanced && session.curve_row.mirror { 1.0 } else { last.index as f64 / requested.saturating_sub(1).max(1) as f64 };
            if let Some(value) = session.count_end_y
                && let Some(value) = count_linear_handle(ui, view_id, "EndYOffset", last.point, end_y, last.spec.length_mm * 0.275,
                    value, 1.0 / fraction, egui::Color32::YELLOW, &project, rect) { option = Some(value); }
            if let Some(value) = session.count_end_z
                && let Some(value) = count_linear_handle(ui, view_id, "EndZOffset", last.point, end_z, last.spec.length_mm * 0.275,
                    value, 1.0 / fraction, egui::Color32::from_rgb(255, 100, 100), &project, rect) { option = Some(value); }
        }
        if let Some(option) = option {
            let result = self.controller.submit(&option);
            self.feedback(result);
            ui.ctx().request_repaint();
        }
    }

    pub(super) fn gem_placement_panel_ui(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.controller.gem_placement_session() else { return; };
        if !matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti | GemPlacementTool::OnSurface | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve | GemPlacementTool::Profile | GemPlacementTool::Guides | GemPlacementTool::Follow | GemPlacementTool::Flow | GemPlacementTool::Splop) {
            return;
        }
        let document = self.controller.document();
        let mut action = None;
        if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::OnCurveMulti
            | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve | GemPlacementTool::OnSurface)
            && !session.curve_preview_is_current(&self.controller) {
            ui.colored_label(super::theme::TITLE, "Source changed; reopen the builder to preview again.");
        }
        if session.tool == GemPlacementTool::OnCurve {
            for conflict in &session.conflicts {
                ui.colored_label(super::theme::TITLE, conflict);
            }
        }

        ui.scope(|ui| {
                if session.tool == GemPlacementTool::Splop {
                    ui.horizontal(|ui| {
                        if placement_art::tile(ui, Illustration::GuideNorth, "Gem", 76., session.builder_pick == Some(GemBuilderPick::SplopGem)).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::SplopGem));
                        }
                        ui.label(format!("{} gem(s)", session.splop_source_count()));
                        if placement_art::tile(ui, Illustration::Surface, "Surface", 76., session.builder_pick == Some(GemBuilderPick::SplopSurface)).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::SplopSurface));
                        }
                        ui.label(object_label(document, session.surface_source_id()));
                    });
                    builder_flag(ui, "Copy", "Copy", session.splop_copy, &mut action);
                    builder_flag(ui, "Rigid", "Rigid", session.splop_rigid, &mut action);
                    builder_number(ui, "Reference radius", "ReferenceRadius", session.splop_radii[0], 0.01..=100., " mm", &mut action);
                    builder_number(ui, "Target radius", "TargetRadius", session.splop_radii[1], 0.01..=100., " mm", &mut action);
                    if ui.add_enabled(session.splop_source_count() == 1, egui::Button::new("Pick reference center…")).clicked() {
                        action = Some(GemBuilderAction::Pick(GemBuilderPick::SplopCenter));
                    }
                    for (axis, option) in [(0, "CenterX"), (1, "CenterY"), (2, "CenterZ")] {
                        builder_number(ui, option, option, session.splop_center_offset[axis], -100.0..=100.0, " mm", &mut action);
                    }
                } else if session.tool == GemPlacementTool::Flow {
                    ui.horizontal(|ui| {
                        if placement_art::tile(ui, Illustration::GuideNorth, "Gems", 76., session.builder_pick == Some(GemBuilderPick::FlowGem))
                            .on_hover_text(GemBuilderPick::FlowGem.prompt()).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::FlowGem));
                        }
                        ui.label(format!("{} gems", session.flow_source_count()));
                    });
                    if session.builder_pick == Some(GemBuilderPick::FlowGem) {
                        ui.label("Click gems to select or remove them.");
                        if ui.add_enabled(session.flow_source_count() > 0, super::theme::primary_button("Done selecting")).clicked() {
                            action = Some(GemBuilderAction::Option("Enter".to_owned()));
                        }
                    }
                    ui.horizontal(|ui| {
                        let surface = session.flow_base_surface.as_ref().map(|(id, _)| *id);
                        let curve = session.flow_base_curve.as_ref().map(|(id, _)| *id);
                        let art = if surface.is_some() { Illustration::Surface } else { Illustration::Curve };
                        if placement_art::tile(ui, art, "Base", 76., session.builder_pick == Some(GemBuilderPick::FlowBase))
                            .on_hover_text(GemBuilderPick::FlowBase.prompt()).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::FlowBase));
                        }
                        ui.label(object_label(document, surface.or(curve)));
                    });
                    ui.horizontal(|ui| {
                        let surface = session.target_surface.as_ref().map(|(id, _)| *id);
                        let curve = session.target.as_ref().map(|(id, _)| *id);
                        let art = if surface.is_some() { Illustration::Surface } else { Illustration::Curve };
                        if placement_art::tile(ui, art, "Target", 76., session.builder_pick == Some(GemBuilderPick::FlowTarget))
                            .on_hover_text(GemBuilderPick::FlowTarget.prompt()).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::FlowTarget));
                        }
                        ui.vertical(|ui| {
                            ui.label(if surface.is_some() { "Surface" } else if curve.is_some() { "Curve" } else { "Choose curve or surface" });
                            ui.label(object_label(document, surface.or(curve)));
                        });
                    });
                } else if session.tool == GemPlacementTool::Follow {
                    ui.horizontal(|ui| {
                        if placement_art::tile(ui, Illustration::GuideNorth, "Gems", 76., session.builder_pick == Some(GemBuilderPick::FollowGem)).clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::FollowGem));
                        }
                        ui.label(format!("{} gems selected", session.follow_source_count()));
                    });
                    if session.builder_pick == Some(GemBuilderPick::FollowGem) {
                        ui.label("Click gems to select or remove them.");
                        if ui.add_enabled(session.follow_source_count() >= 2, super::theme::primary_button("Done selecting")).clicked() {
                            action = Some(GemBuilderAction::Option("Enter".to_owned()));
                        }
                    }
                } else if matches!(session.tool, GemPlacementTool::Profile | GemPlacementTool::Guides) {
                    ui.horizontal(|ui| {
                        // Keep the source row the same height before and after picking a gem;
                        // otherwise the newly appearing thumbnail pushes the actions below the dock.
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
                        if let Some((_, spec, _)) = session.guide_sources.first() {
                            paint_loader_outline(ui.painter(), &loader_outline(spec), rect.center(),
                                42.0 / spec.length_mm.max(spec.width_mm) as f32, false);
                        } else {
                            ui.painter().circle_stroke(rect.center(), 18.0, egui::Stroke::new(1.0, super::theme::EDGE));
                            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "?",
                                egui::TextStyle::Heading.resolve(ui.style()), super::theme::INK);
                        }
                        if ui.button("Pick gem…").clicked() {
                            action = Some(GemBuilderAction::Pick(GemBuilderPick::GuideGem));
                        }
                        if session.builder_pick.is_some() && ui.button("Back").clicked() {
                            action = Some(GemBuilderAction::CancelPick);
                        }
                    });
                } else if session.tool == GemPlacementTool::OnCurveMulti {
                    ui.horizontal(|ui| {
                        for (label, pick, source) in [("Primary", GemBuilderPick::MultiPrimary, session.curves.first().map(|(id, _)| *id)),
                            ("Secondary", GemBuilderPick::MultiSecondary, session.curves.get(1).map(|(id, _)| *id))] {
                            if placement_art::tile(ui, Illustration::Curve, label, 76.0, session.builder_pick == Some(pick))
                                .on_hover_text(pick.prompt()).clicked() { action = Some(GemBuilderAction::Pick(pick)); }
                            ui.label(object_label(document, source));
                        }
                    });
                    ui.label(format!("{} secondary curve(s)", session.curves.len().saturating_sub(1)));
                    if session.builder_pick.is_some() && ui.button("Back").clicked() { action = Some(GemBuilderAction::CancelPick); }
                } else {
                    placement_source_picker(ui, document, session, &mut action);
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("placement-parameters")
                    .max_height((ui.available_height() - 58.0).max(56.0))
                    .show(ui, |ui| {
                        if session.tool == GemPlacementTool::Splop {
                            builder_number(ui, "Rotation", "Rotation", session.splop.rotation_deg, -360.0..=360.0, "°", &mut action);
                            builder_number(ui, "Vertical offset", "ZOffset", session.splop.z_offset_mm, -100.0..=100.0, " mm", &mut action);
                            ui.label("Click the surface to place the gem, then apply.");
                        } else if session.tool == GemPlacementTool::Flow {
                            ui.label("Choose a base for independent gems and a matching target.");
                            ui.horizontal_wrapped(|ui| {
                                builder_flag(ui, "Copy", "Copy", session.flow_copy, &mut action);
                                builder_flag(ui, "Rigid", "Rigid", session.flow_rigid, &mut action);
                                builder_flag(ui, "Stretch", "Stretch", session.flow_stretch, &mut action);
                            });
                            ui.horizontal_wrapped(|ui| {
                                builder_flag(ui, "Local", "Local", session.flow_local, &mut action);
                                builder_flag(ui, "Line", "Line", session.flow_line, &mut action);
                                builder_flag(ui, "Plane", "Plane", session.flow_plane, &mut action);
                            });
                            for conflict in &session.conflicts {
                                ui.colored_label(super::theme::INK, conflict);
                            }
                        } else if session.tool == GemPlacementTool::Follow {
                            use om9_core::gem_placement::GemNorthAxis::*;
                            ui.label("North Flow Axis · Z to cycle");
                            for conflict in &session.conflicts { ui.colored_label(super::theme::TITLE, conflict); }
                            for (axis, value, label) in [(XPositive,"XPositive","X →"), (XNegative,"XNegative","X ←"),
                                (YPositive,"YPositive","Y →"), (YNegative,"YNegative","Y ←")] {
                                if ui.selectable_label(session.follow_axis == axis, label).clicked() {
                                    builder_option(&mut action, "NorthAxis", value);
                                }
                            }
                        } else if session.tool == GemPlacementTool::OnCurve {
                            let limit = self.controller.scene().map_or(0, |scene| pattern_detail_limit(scene.objects.iter().filter(|object|
                                session.curve_row.object_sources.contains(&object.root))));
                            curve_builder_ui(ui, document, session, limit, self.controller.coordinator().limits(), &mut action);
                        } else if session.tool == GemPlacementTool::OnCurveAdvanced {
                            advanced_curve_builder_ui(ui, document, session, &mut action);
                        } else if session.tool == GemPlacementTool::OnCurveMulti {
                            multi_curve_builder_ui(ui, document, session, &mut action);
                        } else if session.tool == GemPlacementTool::OnSurface {
                            surface_builder_ui(ui, document, session, session.surface_reference_guides(&self.controller).count(), &mut action);
                        } else if session.tool == GemPlacementTool::ListOnCurve {
                            gem_list_builder_ui(ui, document, session, &mut action);
                        } else if session.tool == GemPlacementTool::CountOnCurve {
                            gem_count_builder_ui(ui, document, session, &mut action);
                        } else if session.tool == GemPlacementTool::Profile {
                            gem_profile_builder_ui(ui, session, &mut action);
                        } else {
                            let guide_buttons = [
                                (Illustration::GuideProfile, "Profile", "BezelProfile", session.guide_profile, "Bezel profile"),
                                (Illustration::GuidePoints, "Points", "ProngPoints", session.guide_prong_points, "Prong points"),
                                (Illustration::GuideHorizontal, "H. lines", "HorizontalLines", session.guide_horizontal_lines, "Horizontal prong lines"),
                                (Illustration::GuideVertical, "V. lines", "VerticalLines", session.guide_vertical_lines, "Vertical prong lines"),
                                (Illustration::GuideCulet, "Culet", "Culet", session.guide_culet, "Culet direction"),
                                (Illustration::GuideNorth, "North", "North", session.guide_north, "North direction"),
                                (Illustration::GuideInfo, "Info", "Information", session.guide_information, "Gem dimensions"),
                            ];
                            let spacing = ui.spacing().item_spacing.x;
                            let width = ((ui.available_width() - 2.0 * spacing) / 3.0).max(40.0);
                            for row in guide_buttons.chunks(3) {
                                ui.horizontal(|ui| {
                                    for &(art, label, key, selected, tooltip) in row {
                                        if ui.push_id(key, |ui| placement_art::tile(ui, art, label, width, selected))
                                            .inner.on_hover_text(tooltip).clicked() {
                                            builder_option(&mut action, key, if selected { "Off" } else { "On" });
                                        }
                                    }
                                });
                            }
                            ui.label("Information");
                            if let Some((first, _, _)) = session.guide_sources.first() {
                                let flags = session.guide_flags_for(&self.controller, first.object);
                                if session.guide_sources.iter().skip(1).any(|(stamp, _, _)|
                                    session.guide_flags_for(&self.controller, stamp.object) != flags) {
                                    ui.small("Selected gems have different guide settings.");
                                }
                            }
                            ui.horizontal_wrapped(|ui| {
                                for (label, key, enabled) in [
                                    ("X", "InfoX", session.guide_info_axes[0]),
                                    ("Y", "InfoY", session.guide_info_axes[1]),
                                    ("Z", "InfoZ", session.guide_info_axes[2]),
                                    ("Weight", "InfoWeight", session.guide_info_weight),
                                ] { builder_flag(ui, label, key, enabled, &mut action); }
                            });
                            ui.label("Prong guides: approximate · Round, Oval, Pear, Marquise, Emerald; Princess and Emerald Square (Diamond/Simple); Cushion Square and Octagon (Diamond)");
                            for (label, key, mut length) in [
                                ("Horizontal length", "HorizontalLength", session.guide_horizontal_length),
                                ("Vertical length", "VerticalLength", session.guide_vertical_length),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.label(label);
                                    if ui.add(egui::DragValue::new(&mut length).speed(0.05).suffix(" mm")).changed() {
                                        builder_option(&mut action, key, length);
                                    }
                                });
                            }
                            ui.horizontal(|ui| {
                                ui.label("Profile");
                                if ui.selectable_label(!session.guide_scale_mode, "Offset").clicked() {
                                    builder_option(&mut action, "GuideMode", "Offset");
                                }
                                if ui.selectable_label(session.guide_scale_mode, "Scale").clicked() {
                                    builder_option(&mut action, "GuideMode", "Scale");
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(if session.guide_scale_mode { "Scale" } else { "Offset" });
                                let mut amount = session.guide_amount;
                                if ui.add(egui::DragValue::new(&mut amount).speed(0.1)
                                    .suffix(if session.guide_scale_mode { " %" } else { " mm" })).changed() {
                                    builder_option(&mut action, "GuideAmount", amount);
                                }
                                if ui.button("Reset").clicked() {
                                    action = Some(GemBuilderAction::Option("Reset".to_owned()));
                                }
                            });
                            ui.label(format!("{} gem(s)", session.guide_sources.len()));
                            ui.horizontal_wrapped(|ui| {
                                if ui.add_enabled(session.guide_sources.len() == 1, egui::Button::new("View Gem")).clicked() {
                                    action = Some(GemBuilderAction::ViewGem);
                                }
                                if ui.add_enabled(session.guide_saved_cameras.is_some(), egui::Button::new("View Reset")).clicked() {
                                    action = Some(GemBuilderAction::ResetGemView);
                                }
                            });
                        }
                    });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let count = session.preview_count();
                    let guide_only = session.tool == GemPlacementTool::Guides && !session.guide_sources.is_empty();
                    let flow_ready = !matches!(session.tool, GemPlacementTool::Flow | GemPlacementTool::Follow) || session.conflicts.is_empty();
                    if ui.add_enabled((count > 0 || guide_only) && session.builder_pick.is_none() && !self.object_browser_open && flow_ready, super::theme::primary_button("Apply")).clicked() {
                        action = Some(GemBuilderAction::Option("Apply".to_owned()));
                    }
                    if ui.button("Cancel").clicked() {
                        action = Some(GemBuilderAction::Option("Cancel".to_owned()));
                    }
                    let summary = if guide_only && count == 0 { format!("{} gem(s)", session.guide_sources.len()) }
                        else { format!("{count} in preview") };
                    ui.colored_label(super::theme::ACCENT, summary);
                });
            });
        if let Some(action) = action {
            let result = match action {
                GemBuilderAction::Option(command) => self.controller.submit(&command),
                GemBuilderAction::Pick(pick) => self.controller.request_gem_builder_pick(pick),
                GemBuilderAction::List(specs) => self.controller.gem_list_set_specs(specs),
                GemBuilderAction::CountGem(spec) => self.controller.gem_count_set_shape(spec),
                GemBuilderAction::AddSelected => self.controller.gem_list_add_selected(),
                GemBuilderAction::ViewGem => self.controller.gem_guides_view_gem(),
                GemBuilderAction::ResetGemView => self.controller.gem_guides_view_reset(),
                GemBuilderAction::BrowseObjects => {
                    self.object_browser_open = true;
                    if self.object_browser_path.is_empty() {
                        self.object_browser_path = std::env::current_dir().unwrap_or_default().join("Resources").to_string_lossy().into_owned();
                    }
                    match crate::object_library::list(std::path::Path::new(&self.object_browser_path), self.controller.coordinator().limits()) {
                        Ok(items) => { self.object_browser_items = items; Ok(()) },
                        Err(error) => Err(error),
                    }
                },
                GemBuilderAction::CancelPick => {
                    self.controller.cancel_gem_builder_pick();
                    Ok(())
                }
            };
            self.refresh_command_prompt();
            self.feedback(result);
        }
    }

    pub(super) fn object_browser_panel_ui(&mut self, ui: &mut egui::Ui) {
        if !self.object_browser_open { self.object_browser_preview = None; self.object_browser_selected = None; return; }
        if self.object_browser_preview.as_ref().is_some_and(|p| !p.staged.is_current(self.controller.coordinator())) {
            self.object_browser_preview = None;
            self.object_browser_selected = None;
        }
        let mut reload = false;
        let mut select = None;
        let mut apply = false;
        ui.scope(|ui| {
            ui.label("Browse a user-owned 3DM library");
            ui.text_edit_singleline(&mut self.object_browser_path);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open folder").clicked() { reload = true; }
                if ui.button("Up").clicked() {
                    if let Some(parent) = std::path::Path::new(&self.object_browser_path).parent() {
                        self.object_browser_path = parent.to_string_lossy().into_owned(); reload = true;
                    }
                }
            });
            ui.vertical(|ui| {
                egui::ScrollArea::vertical().id_salt("object-browser-catalog").max_height(160.).show(ui, |ui| {
                    for (index, item) in self.object_browser_items.iter().enumerate() {
                        let label = match item { crate::object_library::LibraryItem::Folder { name, .. } => format!("▸ {name}"),
                            crate::object_library::LibraryItem::Object { name, .. } => format!("◇ {name}") };
                        if ui.button(label).clicked() { select = Some(index); }
                    }
                });
                ui.label("Object preview");
                let size = ui.available_width().clamp(80., 190.);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 3., super::theme::SELECTED);
                if let Some(preview) = &self.object_browser_preview {
                    draw_object_library_preview(&painter, rect, preview);
                } else { painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Select an object", egui::FontId::proportional(13.), super::theme::INK); }
            });
            if self.object_browser_preview.as_ref().is_some_and(|preview| preview.width.is_none()) {
                ui.label("The object has no measurable display width for a curve preview.");
            }
            if self.object_browser_preview.as_ref().is_some_and(|preview| !preview.source_measured) {
                ui.label("Curve preview width uses display samples.");
            }
            let plan = self.object_browser_preview.as_ref().filter(|preview| preview.width.is_some())
                .map(|preview| self.controller.gem_browser_plans(preview)
                    .map(|plans| plans.iter().map(|plan| plan.stations.len()).sum::<usize>())
                    .map_err(|error| error.to_string()));
            if let Some(Err(error)) = &plan { ui.label(error); }
            if let (Some(Ok(count)), Some(preview)) = (&plan, &self.object_browser_preview) {
                let limit = pattern_detail_limit(preview.scene.objects.iter().filter(|object|
                    object.visible && preview.staged.roots().contains(&object.root)));
                if *count > limit { ui.small(format!("Preview: first {limit} objects in detail; remaining positions shown as points.")); }
            }
            let ready = self.object_browser_selected.is_some() && self.object_browser_preview.as_ref()
                .is_some_and(|preview| preview.source_measured && preview.width.is_some())
                && matches!(plan, Some(Ok(count)) if count > 0)
                && self.controller.gem_placement_session().is_some_and(|session| session.edit_row.is_none());
            if ui.add_enabled(ready, super::theme::primary_button("Apply to curve")).clicked() { apply = true; }
            ui.label("The source object is retained in the document for later editing.");
        });
        if apply {
            let result = self.apply_object_browser_selection();
            self.feedback(result);
            return;
        }
        if let Some(index) = select && let Some(item) = self.object_browser_items.get(index).cloned() {
            match item {
                crate::object_library::LibraryItem::Folder { path, .. } => { self.object_browser_path = path.to_string_lossy().into_owned(); reload = true; }
                item @ crate::object_library::LibraryItem::Object { .. } => {
                    let result = crate::three_dm_host::ThreeDmHost::configured().and_then(|host|
                        crate::object_library::stage_object(&item, &host, self.controller.coordinator(), self.controller.document().id,
                            &om9_core::transaction::Cancellation::default()))
                        .and_then(|stage| stage.into_preview(self.controller.coordinator()));
                    match result { Ok(preview) => { self.object_browser_selected = Some(item); self.object_browser_preview = Some(preview); },
                        Err(error) => { self.object_browser_preview = None; self.object_browser_selected = None; self.feedback(Err(error)); } }
                }
            }
        }
        if reload {
            self.object_browser_preview = None;
            self.object_browser_selected = None;
            match crate::object_library::list(std::path::Path::new(&self.object_browser_path), self.controller.coordinator().limits()) {
                Ok(items) => self.object_browser_items = items,
                Err(error) => { self.object_browser_items.clear(); self.feedback(Err(error)); }
            }
        }
    }

    pub(super) fn apply_object_browser_selection(&mut self) -> om9_core::Result<()> {
        let item = self.object_browser_selected.as_ref().ok_or(om9_core::Error::Missing("object library selection"))?;
        let preview = self.object_browser_preview.as_ref().ok_or(om9_core::Error::Missing("object library preview"))?;
        let host = crate::three_dm_host::ThreeDmHost::configured()?;
        self.controller.gem_browser_apply(item, preview, &host)?;
        self.object_browser_open = false;
        self.object_browser_preview = None;
        self.object_browser_selected = None;
        self.refresh_command_prompt();
        Ok(())
    }

    fn refresh_command_prompt(&mut self) {
        self.transcript.set_prompt(&self.live_command_prompt());
    }

    pub(super) fn gem_panel_ui(&mut self, ui: &mut egui::Ui) {
        if let Some(editor) = self.controller.gem_editor().cloned() {
            self.gem_editor_window(ui, editor);
            return;
        }
        let Some(session) = self.controller.gem_session().cloned() else {
            return;
        };
        let mut session = session;
        let replacement_current = session.replace.is_none_or(|target| session.replace_source.as_ref()
            .is_some_and(|source| source.object == target && self.controller.document().resolve(source).is_ok()));

        let mut apply = false;
        let mut cancel = false;
        let mut on_surface = false;
        let mut add_positioner_copy = false;
        ui.scope(|ui| {
                if session.tool == GemTool::Loader {
                    ui.spacing_mut().item_spacing.y = 2.0;
                }
                match session.tool {
                    GemTool::Loader => {
                        egui::ScrollArea::vertical()
                            .id_salt("loader-parameters")
                            .max_height((ui.available_height() - 64.0).max(56.0))
                            .show(ui, |ui| loader_ui(ui, &mut session));
                    }
                    crate::session::gem::GemTool::Custom => custom_ui(ui, &mut session),
                    crate::session::gem::GemTool::Emerald
                    | crate::session::gem::GemTool::Baguette => emerald_ui(ui, &mut session),
                    crate::session::gem::GemTool::Positioner => positioner_ui(ui, &mut session, &mut add_positioner_copy),
                }
                ui.separator();
                ui.colored_label(super::theme::ACCENT, session.summary());
                if session.replace.is_some() {
                    ui.label("Replace selected gem");
                    if !replacement_current { ui.colored_label(super::theme::TITLE, "Selected gem changed; cancel and reopen Gem Loader."); }
                }
                ui.horizontal_wrapped(|ui| {
                    let apply_button = ui.add_enabled(replacement_current && session.spec().is_ok(), super::theme::primary_button("Apply"));
                    let apply_button = if session.tool == GemTool::Loader && session.replace.is_none() {
                        apply_button.on_hover_text(if session.points.is_empty() {
                            "Pick points in the viewport, or Apply to place at F4."
                        } else {
                            "Apply to place the previewed gems."
                        })
                    } else {
                        apply_button
                    };
                    if apply_button.clicked() {
                        apply = true;
                    }
                    if !session.points.is_empty() && ui.button("Undo Point").clicked() {
                        session.points.pop();
                    }
                    if session.tool == crate::session::gem::GemTool::Loader
                        && ui.button("On Surface").clicked()
                    {
                        on_surface = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
        if on_surface {
            if let Some(slot) = self.controller.gem_session_mut() {
                *slot = session;
            }
            let result = self.controller.submit("OnSurface");
            self.feedback(result);
            return;
        }
        if cancel {
            self.controller.gem_cancel();
            self.refresh_command_prompt();
            self.status.info("Gem command canceled");
            return;
        }
        if let Some(slot) = self.controller.gem_session_mut() {
            *slot = session;
        }
        if add_positioner_copy {
            let result = self.controller.gem_positioner_add_copy();
            self.feedback(result);
        }
        if apply {
            match self.controller.gem_apply() {
                Ok(()) => {
                    self.refresh_command_prompt();
                    self.status.info("Gem committed");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
        }
    }

    fn gem_editor_window(&mut self, ui: &mut egui::Ui, mut editor: GemPropertiesEditor) {

        let mut apply = false;
        let mut close = false;
        ui.scope(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut editor.label);
                });
                ui.horizontal(|ui| {
                    ui.label("Material");
                    ui.text_edit_singleline(&mut editor.material);
                });
                let mut color = egui::Color32::from_rgba_unmultiplied(
                    editor.color[0],
                    editor.color[1],
                    editor.color[2],
                    editor.color[3],
                );
                ui.horizontal(|ui| {
                    ui.label("Color");
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        editor.color = [color.r(), color.g(), color.b(), color.a()];
                    }
                    if ui.button("Material color").clicked()
                        && let Some(default) = material_color(&editor.material)
                    {
                        editor.color = default;
                    }
                });
                ui.separator();
                if editor.shared_definition() {
                    ui.label("This gem is shared by several instances; only name, material, colour and layer can change.");
                }
                ui.add_enabled_ui(editor.editable_geometry(), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Length");
                        ui.add(
                            egui::DragValue::new(&mut editor.length_mm)
                                .speed(0.05)
                                .suffix(" mm"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Width");
                        ui.add(
                            egui::DragValue::new(&mut editor.width_mm)
                                .speed(0.05)
                                .suffix(" mm"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Depth");
                        ui.add(
                            egui::DragValue::new(&mut editor.depth_mm)
                                .speed(0.05)
                                .suffix(" mm"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Girdle");
                        ui.add(
                            egui::DragValue::new(&mut editor.girdle_mm)
                                .speed(0.01)
                                .suffix(" mm"),
                        );
                    });
                });
                ui.separator();
                ui.label(editor.summary());
                if let Some(status) = &editor.status {
                    ui.label(status);
                }
                ui.horizontal(|ui| {
                    if ui.add(super::theme::primary_button("Apply")).clicked() {
                        apply = true;
                    }
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        if close {
            self.controller.gem_properties_close();
            return;
        }
        if let Some(slot) = self.controller.gem_editor_mut() {
            *slot = editor;
        }
        if apply {
            match self.controller.gem_properties_apply() {
                Ok(()) => {
                    self.status.info("Gem properties updated");
                }
                Err(error) => {
                    self.status.error(&error.to_string());
                }
            }
        }
    }
}

pub(super) fn draw_pattern_occurrence(
    painter: &egui::Painter, object: &om9_scene::scene::SceneObject, transform: Transform,
    project: &impl Fn([f64;3]) -> Option<egui::Pos2>, color: egui::Color32,
) {
    let vertex = |point| transform.point(point).ok().and_then(project);
    match object.buffers.as_ref() {
        om9_scene::scene::RenderBuffers::Points { points, .. } => {
            for point in points.iter().take(10_000) { if let Some(p) = vertex(*point) { painter.circle_filled(p, 2.0, color); } }
        }
        om9_scene::scene::RenderBuffers::Curve { points, .. } => {
            for pair in points.windows(2).take(10_000) {
                if let (Some(a), Some(b)) = (vertex(pair[0]), vertex(pair[1])) { painter.line_segment([a,b], egui::Stroke::new(1., color)); }
            }
        }
        om9_scene::scene::RenderBuffers::Mesh { vertices, edges, triangles } => {
            let triangle_edges = triangles.iter().flat_map(|(triangle, _)| [[triangle[0], triangle[1]], [triangle[1], triangle[2]], [triangle[2], triangle[0]]]);
            for edge in edges.iter().copied().chain(triangle_edges.filter(|_| edges.is_empty())).take(10_000) {
                if let (Some(a), Some(b)) = (vertices.get(edge[0] as usize).and_then(|p| vertex(*p)), vertices.get(edge[1] as usize).and_then(|p| vertex(*p))) {
                    painter.line_segment([a,b], egui::Stroke::new(1., color));
                }
            }
        }
    }
}

// Bound per-viewport wire work by source complexity rather than object count.
fn pattern_detail_limit<'a>(objects: impl Iterator<Item = &'a om9_scene::scene::SceneObject>) -> usize {
    let cost = objects.map(|object| match object.buffers.as_ref() {
        om9_scene::scene::RenderBuffers::Points { points, .. } => points.len(),
        om9_scene::scene::RenderBuffers::Curve { points, .. } => points.len().saturating_sub(1),
        om9_scene::scene::RenderBuffers::Mesh { edges, triangles, .. } =>
            if edges.is_empty() { triangles.len().saturating_mul(3) } else { edges.len() },
    }.min(10_000)).fold(0usize, usize::saturating_add).max(1);
    (32_768 / cost).clamp(1, 4096)
}

fn draw_object_library_preview(painter: &egui::Painter, rect: egui::Rect, preview: &crate::object_library::LibraryPreview) {
    let mut lines = Vec::<([f64; 2], [f64; 2])>::new();
    for object in preview.scene.objects.iter().filter(|object| object.visible && preview.staged.roots().contains(&object.root)) {
        let project = |p| object.transform.point(p).ok().map(|p| [p[0] - p[1] * 0.45, p[2] + p[1] * 0.3]);
        let mut push = |a, b| { if lines.len() < 10_000 && let (Some(a), Some(b)) = (project(a), project(b)) { lines.push((a,b)); } };
        match object.buffers.as_ref() {
            om9_scene::scene::RenderBuffers::Curve { points, .. } => for pair in points.windows(2).take(10_000) { push(pair[0], pair[1]); },
            om9_scene::scene::RenderBuffers::Mesh { vertices, edges, triangles } => {
                let wire = edges.iter().copied().chain(triangles.iter().flat_map(|(t,_)| [[t[0],t[1]],[t[1],t[2]],[t[2],t[0]]]).filter(|_| edges.is_empty()));
                for edge in wire.take(10_000) { if let (Some(a), Some(b)) = (vertices.get(edge[0] as usize), vertices.get(edge[1] as usize)) { push(*a,*b); } }
            }
            om9_scene::scene::RenderBuffers::Points { points, .. } => for p in points.iter().take(1_000) {
                push([p[0]-0.01,p[1],p[2]], [p[0]+0.01,p[1],p[2]]);
                push([p[0],p[1],p[2]-0.01], [p[0],p[1],p[2]+0.01]);
            }
        }
        if lines.len() >= 10_000 { break; }
    }
    if lines.is_empty() { return; }
    let mut lo = [f64::INFINITY;2]; let mut hi = [f64::NEG_INFINITY;2];
    for (a,b) in &lines { for p in [a,b] { for i in 0..2 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } } }
    let span = (hi[0]-lo[0]).max(hi[1]-lo[1]);
    if !span.is_finite() || span <= 1e-12 { return; }
    let scale = (rect.width().min(rect.height()) as f64 * 0.85) / span;
    let point = |p: [f64;2]| rect.center() + egui::vec2(((p[0]-(lo[0]+hi[0])*0.5)*scale) as f32, (-(p[1]-(lo[1]+hi[1])*0.5)*scale) as f32);
    for (a,b) in lines { painter.line_segment([point(a),point(b)], egui::Stroke::new(1., super::theme::ACCENT)); }
}

enum GemBuilderAction {
    Option(String),
    Pick(GemBuilderPick),
    CancelPick,
    List(Vec<GemSpec>),
    CountGem(GemSpec),
    AddSelected,
    BrowseObjects,
    ViewGem,
    ResetGemView,
}

fn count_linear_handle(
    ui: &mut egui::Ui,
    view_id: om9_scene::workspace::ViewId,
    key: &'static str,
    origin: [f64; 3],
    axis: [f64; 3],
    distance: f64,
    value: f64,
    value_per_mm: f64,
    color: egui::Color32,
    project: &impl Fn([f64; 3]) -> Option<egui::Pos2>,
    viewport: egui::Rect,
) -> Option<String> {
    let point = std::array::from_fn(|i| origin[i] + axis[i] * distance);
    let next = std::array::from_fn(|i| point[i] + axis[i]);
    let (Some(anchor), Some(next), Some(center)) = (project(point), project(next), project(origin)) else { return None; };
    let pixels_per_mm = next - anchor;
    if pixels_per_mm.length_sq() < 0.25 { return None; }
    let direction = pixels_per_mm.normalized();
    let mut handle = anchor;
    if key == "Spacing" {
        handle += egui::vec2(-direction.y, direction.x) * 16.0;
    } else {
        let projected_distance = (handle - center).dot(direction);
        if projected_distance < 16.0 { handle += direction * (16.0 - projected_distance); }
    }
    if !viewport.contains(handle) { return None; }
    let id = ui.id().with(("gem-count-handle", view_id as u8, key));
    let label = match key {
        "PositionerMoveX" => "Move X", "PositionerMoveY" => "Move Y", "PositionerMoveZ" => "Move Z",
        "PositionerScale" => "Scale", _ => key,
    };
    let response = ui.interact(egui::Rect::from_center_size(handle, egui::Vec2::splat(14.0)), id, egui::Sense::drag())
        .on_hover_text(label);
    let painter = ui.painter().with_clip_rect(viewport);
    if handle.distance_sq(anchor) > 1.0 {
        painter.line_segment([anchor, handle], egui::Stroke::new(1.0, color));
    }
    painter.rect_filled(egui::Rect::from_center_size(handle, egui::Vec2::splat(9.0)), 1.0, color);
    painter.rect_stroke(egui::Rect::from_center_size(handle, egui::Vec2::splat(10.0)), 1.0,
        egui::Stroke::new(1.0, egui::Color32::BLACK), egui::StrokeKind::Inside);
    #[cfg(any(test, feature = "test-fixtures"))]
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-count-linear-rect", view_id as u8, key)), response.rect));
    let drag_id = id.with("drag-origin");
    if response.drag_started() && let Some(start) = ui.input(|input| input.pointer.press_origin()) {
        ui.data_mut(|data| data.insert_temp(drag_id, (start, value, pixels_per_mm)));
    }
    let mut result = None;
    if response.dragged() && let Some(pointer) = response.interact_pointer_pos()
        && let Some((start, original, direction)) = ui.data(|data| data.get_temp::<(egui::Pos2, f64, egui::Vec2)>(drag_id)) {
        let delta = (pointer - start).dot(direction) / direction.length_sq();
        let mut next = original + f64::from(delta) * value_per_mm;
        if matches!(key, "Size" | "EndSize" | "ReferenceRadius" | "TargetRadius") { next = next.max(0.01); }
        if key == "Spacing" { next = next.max(0.0); }
        result = Some(format!("{key}={next}"));
    }
    if response.drag_stopped() { ui.data_mut(|data| data.remove::<(egui::Pos2, f64, egui::Vec2)>(drag_id)); }
    result
}

fn count_angular_handle(
    ui: &mut egui::Ui, view_id: om9_scene::workspace::ViewId, key: &'static str,
    origin: [f64; 3], x: [f64; 3], y: [f64; 3], radius: f64, value: f64, marker_angle: f64,
    project: &impl Fn([f64; 3]) -> Option<egui::Pos2>, viewport: egui::Rect,
) -> Option<String> {
    let at = |angle: f64| std::array::from_fn(|i| origin[i] + radius * (angle.cos() * x[i] + angle.sin() * y[i]));
    let (Some(center), Some(px), Some(py), Some(handle)) =
        (project(origin), project(at(0.0)), project(at(std::f64::consts::FRAC_PI_2)), project(at(marker_angle)))
        else { return None; };
    let u = px - center;
    let v = py - center;
    let det = u.x * v.y - u.y * v.x;
    if det.abs() < 4.0 || !viewport.contains(handle) { return None; }
    let id = ui.id().with(("gem-count-angle", view_id as u8, key));
    let label = match key {
        "PositionerRotateX" => "Rotate X", "PositionerRotateY" => "Rotate Y", "PositionerRotateZ" => "Rotate Z", _ => key,
    };
    let response = ui.interact(egui::Rect::from_center_size(handle, egui::Vec2::splat(14.0)), id, egui::Sense::drag())
        .on_hover_text(label);
    let painter = ui.painter().with_clip_rect(viewport);
    let ring: Vec<_> = (0..=32).filter_map(|step| project(at(std::f64::consts::TAU * step as f64 / 32.0))).collect();
    if ring.len() == 33 { painter.add(egui::Shape::line(ring, egui::Stroke::new(1.0, egui::Color32::LIGHT_GRAY))); }
    painter.circle_filled(handle, 4.5, egui::Color32::WHITE);
    painter.circle_stroke(handle, 5.5, egui::Stroke::new(1.0, egui::Color32::BLACK));
    #[cfg(any(test, feature = "test-fixtures"))]
    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-count-angle-rect", view_id as u8, key)), response.rect));
    let angle = |point: egui::Pos2, center: egui::Pos2, u: egui::Vec2, v: egui::Vec2| {
        let d = point - center;
        let det = u.x * v.y - u.y * v.x;
        let a = (d.x * v.y - d.y * v.x) / det;
        let b = (u.x * d.y - u.y * d.x) / det;
        f64::from(b.atan2(a))
    };
    let drag_id = id.with("drag-origin");
    if response.drag_started() && let Some(start) = ui.input(|input| input.pointer.press_origin()) {
        ui.data_mut(|data| data.insert_temp(drag_id, (value, angle(start, center, u, v), center, u, v)));
    }
    let mut result = None;
    if response.dragged() && let Some(pointer) = response.interact_pointer_pos()
        && let Some((initial, start, center, u, v)) = ui.data(|data| data.get_temp::<(f64, f64, egui::Pos2, egui::Vec2, egui::Vec2)>(drag_id)) {
        let delta = (angle(pointer, center, u, v) - start + std::f64::consts::PI)
            .rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        result = Some(format!("{key}={}", initial + delta.to_degrees()));
    }
    if response.drag_stopped() { ui.data_mut(|data| data.remove::<(f64, f64, egui::Pos2, egui::Vec2, egui::Vec2)>(drag_id)); }
    result
}

fn gem_count_builder_ui(ui: &mut egui::Ui, document: &Document, session: &GemPlacementSession, action: &mut Option<GemBuilderAction>) {
    use om9_core::gem_placement::GemCurveAnchor;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
        paint_loader_outline(ui.painter(), &loader_outline(&session.spec), rect.center(),
            38.0 / session.spec.length_mm.max(session.spec.width_mm) as f32, false);
        ui.vertical(|ui| {
            ui.strong(format!("{} {}", session.spec.cut.label(), session.spec.shape.label()));
            ui.label(format!("{:.2} × {:.2} mm", session.spec.length_mm, session.spec.width_mm));
        });
    });
    egui::CollapsingHeader::new("Gem shape").id_salt("gem-count-shape-picker").show(ui, |ui| {
        if let Some(spec) = gem_count_catalog_ui(ui, &session.spec) {
            *action = Some(GemBuilderAction::CountGem(spec));
        }
    });
    ui.horizontal(|ui| {
        if ui.add_enabled(session.preview_count() > 0 && session.builder_pick.is_none(), egui::Button::new("Copy")).clicked() {
            *action = Some(GemBuilderAction::Option("Copy".to_owned()));
        }
        if ui.add_enabled(session.builder_pick.is_none(), egui::Button::new("Reset")).clicked() {
            *action = Some(GemBuilderAction::Option("Reset".to_owned()));
        }
    });
    let mut count = session.count.or_else(|| session.fit.as_ref().map(|fit| fit.count)).unwrap_or(1).max(1);
    ui.horizontal(|ui| {
        ui.label("Gem count");
        if ui.add(egui::DragValue::new(&mut count).range(1..=1000)).changed() {
            builder_option(action, "Count", count);
        }
        if session.count.is_none() {
            ui.label("Auto fit");
            if ui.button("Use count").clicked() { builder_option(action, "Count", count); }
        }
        else if ui.button("Auto fit").clicked() { builder_option(action, "Count", "Auto"); }
    });
    if let Some(requested) = session.count {
        let placed = session.preview_count();
        if !session.plans.is_empty() && placed < requested {
            ui.label(format!("{placed} of {requested} gems fit on the curve"));
        }
    }
    if session.count.is_none() { ui.label("Set a count to choose the start position and direction."); }
    ui.horizontal_wrapped(|ui| {
        ui.label("Placement");
        for (label, anchor) in [("Girdle", GemCurveAnchor::Girdle), ("Table", GemCurveAnchor::Table), ("Culet", GemCurveAnchor::Culet)] {
            if ui.selectable_label(session.count_anchor == anchor, label).clicked() {
                builder_option(action, "Placement", label);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Culet");
        if ui.selectable_label(!session.count_toward_origin && !session.count_toward_y_axis && session.curve_row.guide.is_none(), "Down").clicked() { builder_option(action, "CuletDir", "Down"); }
        if ui.selectable_label(session.count_toward_origin && session.curve_row.guide.is_none(), "F4").clicked() { builder_option(action, "CuletDir", "F4"); }
        if ui.selectable_label(session.count_toward_y_axis && session.curve_row.guide.is_none(), "Y Axis").clicked() { builder_option(action, "CuletDir", "YAxis"); }
        let guide = session.curve_row.guide.and_then(|id| document.entities.get(&id));
        if ui.selectable_label(guide.is_some_and(|item| matches!(item.geometry, Geometry::Point(_))), "Point…").clicked() {
            *action = Some(GemBuilderAction::Pick(GemBuilderPick::CuletPoint));
        }
        if ui.selectable_label(guide.is_some_and(|item| matches!(item.geometry, Geometry::Curve(_))), "Curve…").clicked() {
            *action = Some(GemBuilderAction::Pick(GemBuilderPick::CuletCurve));
        }
        if ui.selectable_label(guide.is_some_and(|item| matches!(item.geometry, Geometry::Surface(_))), "Surface…").clicked() {
            *action = Some(GemBuilderAction::Pick(GemBuilderPick::CuletSurface));
        }
        builder_flag(ui, "Flip", "Flip", session.count_flip, action);
        ui.add_enabled_ui(guide.is_some_and(|item| matches!(item.geometry, Geometry::Surface(_))), |ui| {
            builder_flag(ui, "Pull", "Pull", session.count_surface_pull, action);
        });
    });
    ui.add_enabled_ui(session.count.is_some(), |ui| {
        ui.horizontal(|ui| {
            ui.label("Direction");
            if ui.selectable_label(session.list_reverse, "Start").clicked() { builder_option(action, "Direction", "Start"); }
            if ui.selectable_label(!session.list_reverse, "End").clicked() { builder_option(action, "Direction", "End"); }
        });
        builder_number(ui, "Position", "Position", session.count_position, 0.0..=100.0, " %", action);
    });
    ui.add_enabled_ui(session.count.is_some(), |ui| {
        builder_flag(ui, "Taper gems", "TaperGems", session.end_spec.is_some(), action);
        builder_flag(ui, "Taper spacing", "TaperSpacing", session.curve_row.taper_gap, action);
        builder_flag(ui, "Taper Z offset", "TaperZOffset", session.count_end_z.is_some(), action);
        builder_flag(ui, "Taper Y offset", "TaperYOffset", session.count_end_y.is_some(), action);
    });
    let mut fields = vec![
        field(Illustration::Gap, "Spacing", "Spacing", session.gap_mm, 0.0..=5.0, " mm"),
        field(Illustration::Size, "Size", "Size", session.spec.length_mm, 0.3..=15.0, " mm"),
        field(Illustration::Offset, "Z Offset", "ZOffset", session.params.z_offset_mm, -5.0..=5.0, " mm"),
        field(Illustration::Tilt, "Tilt", "Tilt", session.count_tilt_deg, -180.0..=180.0, "°"),
        field(Illustration::Roll, "Roll", "Roll", session.params.rotation_deg, -180.0..=180.0, "°"),
    ];
    if let Some(end) = &session.end_spec {
        fields.push(field(Illustration::Size, "End size", "EndSize", end.length_mm, 0.3..=15.0, " mm"));
    }
    if let Some(end) = session.count_end_z {
        fields.push(field(Illustration::Offset, "End Z Offset", "EndZOffset", end, -5.0..=5.0, " mm"));
    }
    if session.count.is_some() {
        fields.push(field(Illustration::Offset, "Y Offset", "YOffset", session.count_start_y, -5.0..=5.0, " mm"));
    }
    if let Some(end) = session.count_end_y {
        fields.push(field(Illustration::Offset, "End Y Offset", "EndYOffset", end, -5.0..=5.0, " mm"));
    }
    builder_field_selector(ui, &fields, 3, action);
}

fn gem_count_catalog_ui(ui: &mut egui::Ui, current: &GemSpec) -> Option<GemSpec> {
    let id = ui.id().with("gem-count-picker-state");
    let mut picker = ui.data_mut(|data| data.get_temp::<(GemCut, GemShape, usize, bool)>(id))
        .unwrap_or((current.cut, current.shape, 1, false));
    let previous_cut = picker.0;
    egui::ComboBox::from_id_salt("gem-count-cut").selected_text(picker.0.label()).show_ui(ui, |ui| {
        for cut in GemCut::ALL { ui.selectable_value(&mut picker.0, cut, cut.label()); }
    });
    if picker.0 != previous_cut {
        picker.1 = picker.0.loader_shapes()[0];
        picker.2 = 1;
        picker.3 = false;
    }
    let library = gem_library();
    let mut selected = None;
    if picker.3 {
        if ui.button("Gem Shape").clicked() { picker.3 = false; }
        if let Some(asset) = library.asset(picker.1, picker.0) {
            ui.horizontal_wrapped(|ui| {
                ui.strong(picker.1.label());
                for page in 1..=asset.size_page_count() { ui.selectable_value(&mut picker.2, page, page.to_string()); }
            });
            ui.label("Shape changes keep the row diameter");
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                let width = ((ui.available_width() - 16.0) / 5.0).clamp(32.0, 58.0);
                let sizes = &asset.sizes[asset.size_page_range(picker.2)];
                let largest = sizes.iter().map(|size| size.length_mm.max(size.width_mm)).fold(0.0_f64, f64::max);
                egui::Grid::new("gem-count-sizes").num_columns(5).spacing([4.0, 4.0]).show(ui, |ui| {
                    for (index, size) in sizes.iter().enumerate() {
                        let label = format!("{:.1}×{:.1}", size.length_mm, size.width_mm);
                        let response = loader_gem_tile(ui, asset, size, &label, false, width, 26.0 / largest as f32)
                            .on_hover_text(format!("{:.2} × {:.2} × {:.2} mm", size.length_mm, size.width_mm, size.depth_mm));
                        #[cfg(test)]
                        ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-count-size-rect", index)), response.rect));
                        if response.clicked() {
                            selected = asset.spec_for(size).ok();
                        }
                        if (index + 1) % 5 == 0 { ui.end_row(); }
                    }
                });
            });
        }
    } else {
        let width = ((ui.available_width() - 16.0) / 5.0).clamp(32.0, 58.0);
        egui::Grid::new("gem-count-shapes").num_columns(5).spacing([4.0, 4.0]).show(ui, |ui| {
            for (index, shape) in picker.0.loader_shapes().iter().copied().enumerate() {
                if let Some(asset) = library.asset(shape, picker.0)
                    && let Some(size) = asset.sizes.get(asset.sizes.len() / 2) {
                    let response = loader_gem_tile(ui, asset, size, shape.label(), false, width,
                        26.0 / size.length_mm.max(size.width_mm) as f32);
                    #[cfg(test)]
                    ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new(("gem-count-shape-rect", shape.label())), response.rect));
                    if response.clicked() {
                        picker.1 = shape;
                        picker.2 = 1;
                        picker.3 = true;
                    }
                }
                if (index + 1) % 5 == 0 { ui.end_row(); }
            }
        });
    }
    ui.data_mut(|data| data.insert_temp(id, picker));
    selected
}

fn gem_profile_builder_ui(ui: &mut egui::Ui, session: &GemPlacementSession, action: &mut Option<GemBuilderAction>) {
    builder_field_selector(ui, &[
        field(Illustration::ProfileWidth, "Width", "Width", session.profile_size[0], 0.01..=100.0, " mm"),
        field(Illustration::ProfileHeight, "Height", "Height", session.profile_size[1], 0.01..=100.0, " mm"),
        field(Illustration::ProfileTwist, "Twist", "Twist", session.profile_rotation[0], -180.0..=180.0, "°"),
        field(Illustration::ProfileTilt, "Tilt", "Tilt", session.profile_rotation[1], -180.0..=180.0, "°"),
        field(Illustration::ProfileRoll, "Roll", "Roll", session.profile_rotation[2], -180.0..=180.0, "°"),
        field(Illustration::ProfileX, "X Offset", "XOffset", session.profile_offset[0], -100.0..=100.0, " mm"),
        field(Illustration::ProfileY, "Y Offset", "YOffset", session.profile_offset[1], -100.0..=100.0, " mm"),
        field(Illustration::ProfileZ, "Z Offset", "ZOffset", session.profile_offset[2], -100.0..=100.0, " mm"),
    ], 4, action);
    ui.horizontal(|ui| {
        if ui.selectable_label(session.profile_editing, "Edit points").clicked() {
            *action = Some(GemBuilderAction::Option(if session.profile_editing { "Move" } else { "Edit" }.to_owned()));
        }
        if ui.add_enabled(!session.guide_curves.is_empty() && session.builder_pick.is_none(), egui::Button::new("Add"))
            .on_hover_text("Create another profile and keep the builder open.").clicked() {
            *action = Some(GemBuilderAction::Option("Add".to_owned()));
        }
        if ui.add_enabled(!session.guide_curves.is_empty() && session.builder_pick.is_none(), egui::Button::new("Select Rail…")).clicked() {
            *action = Some(GemBuilderAction::Pick(GemBuilderPick::ProfileRail));
        }
        if ui.button("Reset").clicked() { *action = Some(GemBuilderAction::Option("Reset".to_owned())); }
    });
}

fn gem_list_builder_ui(ui: &mut egui::Ui, document: &Document, session: &GemPlacementSession, action: &mut Option<GemBuilderAction>) {
    use om9_core::gem_placement::GemCurveAnchor;
    ui.horizontal(|ui| {
        if ui.add_enabled(session.preview_count() > 0 && session.builder_pick.is_none(), egui::Button::new("Copy")).clicked() {
            *action = Some(GemBuilderAction::Option("Copy".to_owned()));
        }
        if ui.add_enabled(session.builder_pick.is_none(), egui::Button::new("Reset")).clicked() {
            *action = Some(GemBuilderAction::Option("Reset".to_owned()));
        }
    });
    builder_number(ui, "Position", "Position", session.list_position, 0.0..=100.0, " %", action);
    ui.horizontal_wrapped(|ui| {
        ui.label("Placement");
        for (label, anchor) in [("Girdle", GemCurveAnchor::Girdle), ("Table", GemCurveAnchor::Table), ("Culet", GemCurveAnchor::Culet)] {
            if ui.selectable_label(session.count_anchor == anchor, label).clicked() { builder_option(action, "Placement", label); }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Culet");
        let guide = session.curve_row.guide.and_then(|id| document.entities.get(&id));
        if ui.selectable_label(!session.count_toward_origin && !session.count_toward_y_axis && guide.is_none(), "Down").clicked() { builder_option(action, "CuletDir", "Down"); }
        if ui.selectable_label(session.count_toward_origin && guide.is_none(), "F4").clicked() { builder_option(action, "CuletDir", "F4"); }
        if ui.selectable_label(session.count_toward_y_axis && guide.is_none(), "Y Axis").clicked() { builder_option(action, "CuletDir", "YAxis"); }
        for (label, pick, selected) in [
            ("Point…", GemBuilderPick::CuletPoint, guide.is_some_and(|e| matches!(e.geometry, Geometry::Point(_)))),
            ("Curve…", GemBuilderPick::CuletCurve, guide.is_some_and(|e| matches!(e.geometry, Geometry::Curve(_)))),
            ("Surface…", GemBuilderPick::CuletSurface, guide.is_some_and(|e| matches!(e.geometry, Geometry::Surface(_)))),
        ] { if ui.selectable_label(selected, label).clicked() { *action = Some(GemBuilderAction::Pick(pick)); } }
        builder_flag(ui, "Flip", "Flip", session.count_flip, action);
        ui.add_enabled_ui(guide.is_some_and(|e| matches!(e.geometry, Geometry::Surface(_))), |ui| {
            builder_flag(ui, "Pull", "Pull", session.count_surface_pull, action);
        });
    });
    builder_flag(ui, "Taper Y Offset", "TaperYOffset", session.count_end_y.is_some(), action);
    builder_flag(ui, "Taper Z Offset", "TaperZOffset", session.count_end_z.is_some(), action);
    let mut fields = vec![
        field(Illustration::Gap, "Spacing", "Spacing", session.gap_mm, 0.0..=100.0, " mm"),
        field(Illustration::Offset, "Y Offset", "YOffset", session.count_start_y, -10.0..=10.0, " mm"),
        field(Illustration::Offset, "Z Offset", "ZOffset", session.params.z_offset_mm, -10.0..=10.0, " mm"),
        field(Illustration::Tilt, "Tilt", "Tilt", session.count_tilt_deg, -180.0..=180.0, "°"),
        field(Illustration::Roll, "Roll", "Roll", session.params.rotation_deg, -180.0..=180.0, "°"),
    ];
    if let Some(value) = session.count_end_y { fields.push(field(Illustration::Offset, "End Y", "EndYOffset", value, -10.0..=10.0, " mm")); }
    if let Some(value) = session.count_end_z { fields.push(field(Illustration::Offset, "End Z", "EndZOffset", value, -10.0..=10.0, " mm")); }
    builder_field_selector(ui, &fields, 3, action);
    ui.horizontal(|ui| {
        ui.label("Direction");
        if ui.selectable_label(session.list_reverse, "Start").clicked() {
            builder_option(action, "Direction", "Start");
        }
        if ui.selectable_label(!session.list_reverse, "End").clicked() {
            builder_option(action, "Direction", "End");
        }
    });
    ui.collapsing("Add gems", |ui| {
        let id = ui.id().with("gem-list-picker");
        let mut picker = ui.data_mut(|data| data.get_temp::<(GemCut, GemShape, usize, bool)>(id))
            .unwrap_or((GemCut::Diamond, GemShape::Round, 1, false));
        let previous_cut = picker.0;
        egui::ComboBox::from_id_salt("gem-list-cut")
            .selected_text(picker.0.label())
            .show_ui(ui, |ui| {
                for cut in GemCut::ALL {
                    ui.selectable_value(&mut picker.0, cut, cut.label());
                }
            });
        if picker.0 != previous_cut {
            picker.1 = picker.0.loader_shapes()[0];
            picker.2 = 1;
            picker.3 = false;
        }
        let library = gem_library();
        if picker.3 {
            if ui.button("Gem Shape").clicked() { picker.3 = false; }
            if let Some(asset) = library.asset(picker.1, picker.0) {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(picker.1.label());
                    for page in 1..=asset.size_page_count() {
                        ui.selectable_value(&mut picker.2, page, page.to_string());
                    }
                });
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    let width = ((ui.available_width() - 16.0) / 5.0).clamp(32.0, 58.0);
                    let sizes = &asset.sizes[asset.size_page_range(picker.2)];
                    let largest = sizes.iter().map(|size| size.length_mm.max(size.width_mm))
                        .fold(0.0_f64, f64::max);
                    egui::Grid::new("gem-list-sizes").num_columns(5).spacing([4.0, 4.0]).show(ui, |ui| {
                        for (index, size) in sizes.iter().enumerate() {
                            let label = format!("{:.1}×{:.1}", size.length_mm, size.width_mm);
                            if loader_gem_tile(ui, asset, size, &label, false, width,
                                26.0 / largest as f32)
                                .on_hover_text(format!("{:.2} × {:.2} × {:.2} mm", size.length_mm, size.width_mm, size.depth_mm))
                                .clicked()
                                && let Ok(spec) = asset.spec_for(size)
                            {
                                let mut specs = session.list_specs.clone();
                                specs.push(spec);
                                *action = Some(GemBuilderAction::List(specs));
                            }
                            if (index + 1) % 5 == 0 { ui.end_row(); }
                        }
                    });
                });
            }
        } else {
            let width = ((ui.available_width() - 16.0) / 5.0).clamp(32.0, 58.0);
            egui::Grid::new("gem-list-shapes").num_columns(5).spacing([4.0, 4.0]).show(ui, |ui| {
                for (index, shape) in picker.0.loader_shapes().iter().copied().enumerate() {
                    if let Some(asset) = library.asset(shape, picker.0)
                        && let Some(size) = asset.sizes.get(asset.sizes.len() / 2)
                        && loader_gem_tile(ui, asset, size, shape.label(), false, width,
                            26.0 / size.length_mm.max(size.width_mm) as f32).clicked()
                    {
                        picker.1 = shape;
                        picker.2 = 1;
                        picker.3 = true;
                    }
                    if (index + 1) % 5 == 0 { ui.end_row(); }
                }
            });
        }
        ui.data_mut(|data| data.insert_temp(id, picker));
    });
    if ui.button("Add selected gems").clicked() {
        *action = Some(GemBuilderAction::AddSelected);
    }
    if ui.button("Pick gem…").clicked() {
        *action = Some(GemBuilderAction::Pick(GemBuilderPick::ListGem));
    }
    for (index, spec) in session.list_specs.iter().enumerate() {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
            let scale = 30.0 / spec.length_mm.max(spec.width_mm) as f32;
            paint_loader_outline(ui.painter(), &loader_outline(spec), rect.center(), scale, false);
            ui.vertical(|ui| {
                ui.label(format!("{} {}", spec.cut.label(), spec.shape.label()));
                ui.label(format!("{:.2} × {:.2} × {:.2} mm", spec.length_mm, spec.width_mm, spec.depth_mm()));
            });
            if ui.add_enabled(index > 0, egui::Button::new("↑")).clicked() {
                let mut specs = session.list_specs.clone();
                specs.swap(index, index - 1);
                *action = Some(GemBuilderAction::List(specs));
            }
            if ui.add_enabled(index + 1 < session.list_specs.len(), egui::Button::new("↓")).clicked() {
                let mut specs = session.list_specs.clone();
                specs.swap(index, index + 1);
                *action = Some(GemBuilderAction::List(specs));
            }
            if ui.button("×").clicked() {
                let mut specs = session.list_specs.clone();
                specs.remove(index);
                *action = Some(GemBuilderAction::List(specs));
            }
        });
    }
}

fn object_label(document: &Document, id: Option<ObjectId>) -> &str {
    id.and_then(|id| document.entities.get(&id)).map_or("None", |entity| entity.label.as_str())
}

fn multi_curve_builder_ui(ui: &mut egui::Ui, document: &Document, session: &GemPlacementSession, action: &mut Option<GemBuilderAction>) {
    use om9_core::gem_placement::GemCurveAnchor;
    if ui.add_enabled(session.builder_pick.is_none(), egui::Button::new("Reset")).clicked() {
        *action = Some(GemBuilderAction::Option("Reset".to_owned()));
    }
    let mut fields = vec![
        field(Illustration::Start, "Start", "Start", session.curve_row.start, 0.0..=100.0, " %"),
        field(Illustration::End, "End", "End", session.curve_row.end, 0.0..=100.0, " %"),
        field(Illustration::Gap, "Spacing", "Spacing", session.curve_row.gap, -0.1..=5.0, " mm"),
        field(Illustration::SurfaceSpacing, "Row Spacing", "RowSpacing", session.multi_row_spacing, -0.1..=5.0, " mm"),
        field(Illustration::Offset, "Z Offset", "ZOffset", session.params.z_offset_mm, -5.0..=5.0, " mm"),
        field(Illustration::Roll, "Rotate", "Rotate", session.params.rotation_deg, -180.0..=180.0, "°"),
        field(Illustration::Size, "Size", "Size", session.spec.length_mm, 0.3..=15.0, " mm"),
    ];
    if let Some(end) = &session.end_spec {
        fields.push(field(Illustration::Size, "End Size", "EndSize", end.length_mm, 0.3..=15.0, " mm"));
    }
    builder_field_selector(ui, &fields, 3, action);
    builder_flag(ui, "Taper Diameter", "TaperDiameter", session.end_spec.is_some(), action);
    builder_flag(ui, "Taper Spacing", "TaperSpacing", session.curve_row.taper_gap, action);
    ui.add_enabled_ui(!session.curve_row.close, |ui| builder_flag(ui, "Mirror", "Mirror", session.curve_row.mirror, action));
    ui.add_enabled_ui(session.plans.first().is_some_and(|plan| plan.closed), |ui| builder_flag(ui, "Close", "Close", session.curve_row.close, action));
    ui.horizontal_wrapped(|ui| {
        ui.label("Culet");
        let guide = session.curve_row.guide.and_then(|id| document.entities.get(&id));
        for (label, selected) in [("Down", !session.count_toward_origin && !session.count_toward_y_axis && guide.is_none()),
            ("F4", session.count_toward_origin && guide.is_none()), ("YAxis", session.count_toward_y_axis && guide.is_none())] {
            if ui.selectable_label(selected, label).clicked() { builder_option(action, "CuletDir", label); }
        }
        for (label, pick, selected) in [
            ("Point…", GemBuilderPick::CuletPoint, guide.is_some_and(|e| matches!(e.geometry, Geometry::Point(_)))),
            ("Curve…", GemBuilderPick::CuletCurve, guide.is_some_and(|e| matches!(e.geometry, Geometry::Curve(_)))),
            ("Surface…", GemBuilderPick::CuletSurface, guide.is_some_and(|e| matches!(e.geometry, Geometry::Surface(_)))),
        ] { if ui.selectable_label(selected, label).clicked() { *action = Some(GemBuilderAction::Pick(pick)); } }
        builder_flag(ui, "Flip", "Flip", session.count_flip, action);
        ui.add_enabled_ui(guide.is_some_and(|entity| matches!(entity.geometry, Geometry::Surface(_))), |ui| {
            builder_flag(ui, "Pull", "Pull", session.count_surface_pull, action);
        });
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Placement");
        for (label, anchor) in [("Culet", GemCurveAnchor::Culet), ("Girdle", GemCurveAnchor::Girdle), ("Table", GemCurveAnchor::Table)] {
            if ui.selectable_label(session.count_anchor == anchor, label).clicked() { builder_option(action, "Placement", label); }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (mode, command, label) in [(RowFit::Spacing, "Spacing", "Spacing"),
            (RowFit::SizeGems, "Gem", "Size Gems"), (RowFit::Fixed, "Fixed", "Fixed")] {
            if ui.selectable_label(session.curve_row.fit == mode && session.curve_row.center_step.is_none(), label).clicked() {
                builder_option(action, "SpacingMethod", command);
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Pattern");
        for (pattern, label) in [(crate::session::gem_placement::MultiPattern::Square, "Square"),
            (crate::session::gem_placement::MultiPattern::SquarePinched, "SquarePinched"),
            (crate::session::gem_placement::MultiPattern::Hex, "Hex"),
            (crate::session::gem_placement::MultiPattern::Arrow, "Arrow"),
            (crate::session::gem_placement::MultiPattern::ArrowPos, "ArrowPos"),
            (crate::session::gem_placement::MultiPattern::ArrowNeg, "ArrowNeg")] {
            if ui.selectable_label(session.multi_pattern == pattern, label).clicked() { builder_option(action, "Pattern", label); }
        }
    });
}

fn advanced_curve_builder_ui(ui: &mut egui::Ui, document: &Document, session: &GemPlacementSession, action: &mut Option<GemBuilderAction>) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
        paint_loader_outline(ui.painter(), &loader_outline(&session.spec), rect.center(),
            38.0 / session.spec.length_mm.max(session.spec.width_mm) as f32, false);
        ui.vertical(|ui| {
            ui.label(format!("{} · {}", session.spec.cut.label(), session.spec.shape.label()));
            ui.label(format!("{:.2} × {:.2} mm", session.spec.length_mm, session.spec.width_mm));
        });
    });
    egui::CollapsingHeader::new("Gem shape").id_salt("gem-advanced-shape-picker").show(ui, |ui| {
        if let Some(spec) = gem_count_catalog_ui(ui, &session.spec) {
            *action = Some(GemBuilderAction::CountGem(spec));
        }
    });
    ui.horizontal(|ui| {
        if ui.add_enabled(session.preview_count() > 0 && session.builder_pick.is_none(), egui::Button::new("Copy")).clicked() {
            *action = Some(GemBuilderAction::Option("Copy".to_owned()));
        }
        if ui.add_enabled(session.builder_pick.is_none(), egui::Button::new("Reset")).clicked() {
            *action = Some(GemBuilderAction::Option("Reset".to_owned()));
        }
    });
    let mut fields = vec![
        field(Illustration::Start, "Start", "Start", session.curve_row.start, 0.0..=100.0, " %"),
        field(Illustration::Gap, "Spacing", "Spacing", session.curve_row.gap, 0.0..=5.0, " mm"),
        field(Illustration::Offset, "Z Offset", "ZOffset", session.params.z_offset_mm, -5.0..=5.0, " mm"),
        field(Illustration::Offset, "Y Offset", "YOffset", session.count_start_y, -5.0..=5.0, " mm"),
        field(Illustration::Tilt, "Tilt", "Tilt", session.count_tilt_deg, -180.0..=180.0, "°"),
        field(Illustration::Roll, "Rotate", "Rotate", session.params.rotation_deg, -180.0..=180.0, "°"),
        field(Illustration::Size, "Start Size", "Size", session.spec.length_mm, 0.3..=15.0, " mm"),
    ];
    if !session.curve_row.close {
        fields.insert(1, field(Illustration::End, "End", "End", session.curve_row.end, 0.0..=100.0, " %"));
    }
    if let Some(end) = &session.end_spec {
        fields.push(field(Illustration::Size, "End Size", "EndSize", end.length_mm, 0.3..=15.0, " mm"));
    }
    if let Some(value) = session.count_end_y { fields.push(field(Illustration::Offset, "End Y", "EndYOffset", value, -5.0..=5.0, " mm")); }
    if let Some(value) = session.count_end_z { fields.push(field(Illustration::Offset, "End Z", "EndZOffset", value, -5.0..=5.0, " mm")); }
    builder_field_selector(ui, &fields, 3, action);
    ui.horizontal_wrapped(|ui| {
        for (mode, command, label) in [(RowFit::Spacing, "Spacing", "Spacing"),
            (RowFit::SizeGems, "Gem", "Size Gems"), (RowFit::Fixed, "Fixed", "Fixed")] {
            if ui.selectable_label(session.curve_row.fit == mode && session.curve_row.center_step.is_none(), label).clicked() {
                builder_option(action, "SpacingMethod", command);
            }
        }
    });
    builder_flag(ui, "Taper Diameter", "TaperDiameter", session.end_spec.is_some(), action);
    builder_flag(ui, "Taper Spacing", "TaperSpacing", session.curve_row.taper_gap, action);
    ui.add_enabled_ui(!session.curve_row.close, |ui| builder_flag(ui, "Mirror", "Mirror", session.curve_row.mirror, action));
    ui.add_enabled_ui(session.plans.first().is_some_and(|plan| plan.closed), |ui| builder_flag(ui, "Close", "Close", session.curve_row.close, action));
    builder_flag(ui, "Taper Y Offset", "TaperYOffset", session.count_end_y.is_some(), action);
    builder_flag(ui, "Taper Z Offset", "TaperZOffset", session.count_end_z.is_some(), action);
    ui.horizontal_wrapped(|ui| {
        ui.label("Placement");
        for (label, anchor) in [("Girdle", om9_core::gem_placement::GemCurveAnchor::Girdle),
            ("Table", om9_core::gem_placement::GemCurveAnchor::Table), ("Culet", om9_core::gem_placement::GemCurveAnchor::Culet)] {
            if ui.selectable_label(session.count_anchor == anchor, label).clicked() { builder_option(action, "Placement", label); }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Culet");
        let guide = session.curve_row.guide.and_then(|id| document.entities.get(&id));
        for (label, selected) in [("Down", !session.count_toward_origin && !session.count_toward_y_axis && guide.is_none()),
            ("F4", session.count_toward_origin && guide.is_none()), ("YAxis", session.count_toward_y_axis && guide.is_none())] {
            if ui.selectable_label(selected, label).clicked() { builder_option(action, "CuletDir", label); }
        }
        for (label, pick, selected) in [("Point…", GemBuilderPick::CuletPoint, guide.is_some_and(|e| matches!(e.geometry, Geometry::Point(_)))),
            ("Curve…", GemBuilderPick::CuletCurve, guide.is_some_and(|e| matches!(e.geometry, Geometry::Curve(_)))),
            ("Surface…", GemBuilderPick::CuletSurface, guide.is_some_and(|e| matches!(e.geometry, Geometry::Surface(_))))] {
            if ui.selectable_label(selected, label).clicked() { *action = Some(GemBuilderAction::Pick(pick)); }
        }
        builder_flag(ui, "Flip", "Flip", session.count_flip, action);
        ui.add_enabled_ui(guide.is_some_and(|e| matches!(e.geometry, Geometry::Surface(_))), |ui| {
            builder_flag(ui, "Pull", "Pull", session.count_surface_pull, action);
        });
    });
}

fn placement_source_picker(
    ui: &mut egui::Ui,
    document: &Document,
    session: &GemPlacementSession,
    action: &mut Option<GemBuilderAction>,
) {
    let (label, art, source, pick, editable) = if matches!(session.tool, GemPlacementTool::OnCurve | GemPlacementTool::OnCurveAdvanced | GemPlacementTool::CountOnCurve | GemPlacementTool::ListOnCurve) {
        ("Curve", Illustration::Curve, session.curves.first().map(|(id, _)| *id),
            GemBuilderPick::RowCurve, session.edit_row.is_none())
    } else {
        ("Surface", Illustration::Surface, session.surface_source_id(),
            GemBuilderPick::Surface, session.surface_stations.is_empty())
    };
    ui.horizontal(|ui| {
        let button = ui.add_enabled_ui(editable, |ui| {
            placement_art::tile(ui, art, label, 76.0, session.builder_pick == Some(pick))
        }).inner.on_hover_text(pick.prompt());
        if button.clicked() {
            *action = Some(GemBuilderAction::Pick(pick));
        }
        ui.vertical(|ui| {
            if source.is_some() {
                ui.label(object_label(document, source));
            }
            if let Some(active_pick) = session.builder_pick {
                ui.label(active_pick.prompt());
                if ui.small_button("Back").clicked() {
                    *action = Some(GemBuilderAction::CancelPick);
                }
            } else if source.is_none() {
                ui.label(pick.prompt());
            }
        });
    });
}

fn picker_row(
    ui: &mut egui::Ui,
    name: &str,
    value: &str,
    pick: GemBuilderPick,
    editable: bool,
    action: &mut Option<GemBuilderAction>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(name).strong().color(super::theme::TITLE));
        ui.label(value);
        if ui.add_enabled(editable, egui::Button::new("Pick…")).on_hover_text(pick.prompt()).clicked() {
            *action = Some(GemBuilderAction::Pick(pick));
        }
    });
}

fn builder_option(action: &mut Option<GemBuilderAction>, option: &str, value: impl std::fmt::Display) {
    *action = Some(GemBuilderAction::Option(format!("{option}={value}")));
}

fn builder_number(
    ui: &mut egui::Ui,
    label: &str,
    option: &str,
    mut value: f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &str,
    action: &mut Option<GemBuilderAction>,
) {
    ui.push_id(option, |ui| {
        if ui.add(egui::Slider::new(&mut value, range)
            .text(label).suffix(suffix)
            .clamping(egui::SliderClamping::Never)).changed()
        {
            builder_option(action, option, value);
        }
    });
}

struct GemBuilderField {
    art: Illustration,
    label: &'static str,
    option: &'static str,
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &'static str,
}

fn field(
    art: Illustration, label: &'static str, option: &'static str, value: f64,
    range: std::ops::RangeInclusive<f64>, suffix: &'static str,
) -> GemBuilderField {
    GemBuilderField { art, label, option, value, range, suffix }
}

fn builder_field_selector(
    ui: &mut egui::Ui,
    fields: &[GemBuilderField],
    columns: usize,
    action: &mut Option<GemBuilderAction>,
) {
    let id = ui.id().with("gem-active-field");
    let option = ui.data(|data| data.get_temp::<&'static str>(id));
    let mut active = fields.iter().find(|field| option == Some(field.option)).unwrap_or(&fields[0]);
    let spacing = ui.spacing().item_spacing.x;
    let available = ui.available_width();
    let fit = (((available + spacing) / (58.0 + spacing)) as usize).max(1);
    let columns = if fit >= columns { columns } else { fit.min(2) };
    let tile_width = ((available - spacing * (columns - 1) as f32) / columns as f32).floor();
    for row in fields.chunks(columns) {
        ui.horizontal(|ui| {
            for field in row {
                let label = if field.option == "VerticalOffset" { "Offset" } else { field.label };
                let clicked = ui.push_id(field.option, |ui| {
                    placement_art::tile(ui, field.art, label, tile_width, active.option == field.option)
                        .on_hover_text(field.label)
                        .clicked()
                }).inner;
                if clicked {
                    active = field;
                }
            }
        });
    }
    ui.data_mut(|data| data.insert_temp(id, active.option));
    builder_number(ui, active.label, active.option, active.value, active.range.clone(), active.suffix, action);
}

fn builder_flag(ui: &mut egui::Ui, label: &str, option: &str, mut value: bool,
    action: &mut Option<GemBuilderAction>) {
    if ui.checkbox(&mut value, label).changed() {
        builder_option(action, option, value);
    }
}

fn prong_style_thumbnail(ui: &mut egui::Ui, mode: om9_core::settings::prong::ProngMode) -> egui::Response {
    use om9_core::settings::{gems::{GemRow, GemStone}, prong::{ProngParams, place_prongs}};
    let (rect, response) = ui.allocate_exact_size(egui::vec2(70., 30.), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let stones: Vec<_> = [-4., 0., 4.].into_iter().enumerate().filter_map(|(i, x)|
        GemStone::round(i.to_string(), [x, 0., 0.], 3., [0., 0., 1.]).ok()).collect();
    for x in [-4., 0., 4.] {
        painter.circle_stroke(rect.center() + egui::vec2(x * 5., 0.), 7.5, egui::Stroke::new(1., super::theme::ACCENT));
    }
    let params = ProngParams { mode, ..Default::default() };
    if let Ok(row) = GemRow::open(stones) && let Ok(sites) = place_prongs(&row, &params) {
        for site in sites {
            let p = rect.center() + egui::vec2((site.frame.origin[0] * 5.) as f32, (-site.frame.origin[1] * 5.) as f32);
            painter.circle_filled(p, 2., egui::Color32::from_rgb(255, 196, 92));
        }
    }
    response.on_hover_text(mode.name())
}

const MATERIALS: &[(&str, &str)] = &[
    ("diamond", "Diamond"), ("ruby", "Ruby"), ("sapphire", "Sapphire"),
    ("emerald", "Emerald"), ("amethyst", "Amethyst"), ("topaz", "Topaz"), ("clear", "Clear"),
];

fn material_picker(ui: &mut egui::Ui, material: &str) -> Option<&'static str> {
    let current = MATERIALS.iter().find(|(tag, _)| *tag == material).map_or(material, |&(_, label)| label);
    let mut choice = None;
    ui.horizontal(|ui| {
        ui.label("Material");
        egui::ComboBox::from_id_salt("gem-material").selected_text(current).show_ui(ui, |ui| {
            for &(tag, label) in MATERIALS {
                let [r, g, b, _] = material_color(tag).expect("known material");
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(r, g, b), "●");
                    if ui.selectable_label(tag == material, label).clicked() { choice = Some(tag); }
                });
            }
        });
    });
    choice
}

fn curve_builder_ui(
    ui: &mut egui::Ui,
    document: &Document,
    session: &GemPlacementSession,
    detail_limit: usize,
    limits: &om9_core::budget::Limits,
    action: &mut Option<GemBuilderAction>,
) {
    let row = &session.curve_row;
    if !row.object_sources.is_empty() && session.preview_count() > detail_limit {
        ui.small(format!("Preview: first {detail_limit} objects in detail; remaining positions shown as points."));
    }
    egui::CollapsingHeader::new("Adjust").default_open(true).show(ui, |ui| {
        let mut fields = vec![
            field(Illustration::Start, "Start", "Start", row.start, 0.0..=100.0, " %"),
            field(Illustration::End, "End", "End", row.end, 0.0..=100.0, " %"),
            field(Illustration::Gap, "Spacing", "Spacing", row.gap, 0.0..=5.0, " mm"),
            field(Illustration::Offset, "Z Offset", "ZOffset", session.params.z_offset_mm, -5.0..=5.0, " mm"),
            field(Illustration::Roll, "Roll", "Roll", session.params.rotation_deg, -180.0..=180.0, "°"),
            field(Illustration::Size, "Start Size", "StartSize", session.spec.length_mm, 0.3..=15.0, " mm"),
        ];
        if let Some(spec) = &session.end_spec {
            fields.push(field(Illustration::Size, "End Size", "EndSize", spec.length_mm, 0.3..=15.0, " mm"));
        }
        builder_field_selector(ui, &fields, 3, action);
    });
    egui::CollapsingHeader::new("Layout").default_open(true).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (mode, command, label) in [
                (RowFit::Spacing, "Spacing", "Spacing"),
                (RowFit::SizeGems, "SizeGems", "Size Gems"),
                (RowFit::Fixed, "Fixed", "Fixed"),
            ] {
                let active = row.fit == mode && row.count.is_none() && row.center_step.is_none();
                if ui.selectable_label(active, label).clicked() {
                    builder_option(action, "SpacingMethod", command);
                }
            }
        });
        if let Some(count) = row.count {
            ui.horizontal(|ui| {
                ui.label(format!("Count override: {count}"));
                if ui.small_button("Auto count").clicked() {
                    builder_option(action, "Count", "Auto");
                }
            });
        }
        if let Some(step) = row.center_step {
            ui.label(format!("Centre step: {step:.2} mm"));
        }
        let prongs_available = row.object_sources.is_empty()
            || crate::session::gem_placement::object_prong_candidate(document, &row.object_sources, row.object_prong_anchor, &row.object_prong_path, limits).is_ok();
        ui.horizontal_wrapped(|ui| {
            builder_flag(ui, "Mirror", "Mirror", row.mirror, action);
            builder_flag(ui, "Snap to Corners", "SnapToCorners", row.snap_corners, action);
            ui.add_enabled_ui(prongs_available, |ui| builder_flag(ui, "Show Prongs", "ShowProngs", row.show_prongs, action));
        });
        let candidates = row.object_sources.iter().flat_map(|id|
            crate::session::gem_placement::object_prong_candidates(document, &[*id], limits).unwrap_or_default())
            .filter(|candidate| candidate.is_eligible()).collect::<Vec<_>>();
        if candidates.len() > 1 || (!prongs_available && !candidates.is_empty()) {
            ui.horizontal(|ui| {
                ui.label("Prong anchor");
                let is_selected = |candidate: &crate::session::gem_placement::ObjectProngCandidate<'_>|
                    Some(candidate.root) == row.object_prong_anchor && (candidate.path == row.object_prong_path
                        || row.object_prong_path.is_empty() && candidates.iter().filter(|item| item.root == candidate.root).count() == 1);
                let label = |candidate: &crate::session::gem_placement::ObjectProngCandidate<'_>| {
                    let root = document.entities.get(&candidate.root).map_or("Object", |entity| entity.label.as_str());
                    format!("{} · ({:.1}, {:.1}, {:.1})", root, candidate.placement.0[0][3], candidate.placement.0[1][3], candidate.placement.0[2][3])
                };
                let selected = candidates.iter().find(|candidate| is_selected(candidate)).map(&label).unwrap_or_else(|| "Choose gem".to_owned());
                egui::ComboBox::from_id_salt("object-prong-anchor").selected_text(selected).show_ui(ui, |ui| {
                    for candidate in &candidates {
                        ui.horizontal(|ui| {
                            let image = select_gem_thumbnail(ui, &candidate.spec, 32., is_selected(candidate));
                            if image.clicked() || ui.selectable_label(is_selected(candidate), label(candidate)).clicked() {
                                let value = std::iter::once(candidate.root).chain(candidate.path.iter().copied())
                                    .map(|id| id.to_string()).collect::<Vec<_>>().join("/");
                                builder_option(action, "ProngAnchor", value);
                                ui.close();
                            }
                        });
                    }
                });
            });
        }
    });
    if row.show_prongs {
        egui::CollapsingHeader::new("Prongs").default_open(true).show(ui, |ui| {
            if session.spec.shape != GemShape::Round || session.end_spec.as_ref().is_some_and(|spec| spec.shape != GemShape::Round) {
                ui.small("Fancy gem prongs use a round-girdle approximation.");
            }
            ui.horizontal(|ui| {
                let _ = prong_style_thumbnail(ui, row.prong_params.mode);
                egui::ComboBox::from_id_salt("curve-prong-style").selected_text(row.prong_params.mode.name()).show_ui(ui, |ui| {
                    for mode in om9_core::settings::prong::ProngMode::presets() {
                        let name = mode.name();
                        ui.horizontal(|ui| {
                            let picture = prong_style_thumbnail(ui, mode);
                            if picture.clicked() || ui.selectable_label(mode == row.prong_params.mode, &name).clicked() {
                                builder_option(action, "ProngMode", name);
                                ui.close();
                            }
                        });
                    }
                });
            });
            builder_number(ui, if session.end_spec.is_some() { "Large diameter" } else { "Diameter" }, "ProngDiameter", row.prong_params.large_diameter_mm, 0.1..=5.0, " mm", action);
            builder_number(ui, if session.end_spec.is_some() { "Large height" } else { "Height" }, "ProngHeight", row.prong_params.large_height_mm, 0.1..=10.0, " mm", action);
            builder_number(ui, "Drop", "ProngDrop", row.prong_params.drop_mm, 0.0..=5.0, " mm", action);
            if session.end_spec.is_some() {
                builder_flag(ui, "Blend sizes (approximate)", "ProngBlend", row.prong_blend, action);
                ui.small(if row.prong_blend { "Intermediate sizes use a linear blend." } else { "Small values apply to all stones smaller than the largest." });
                builder_number(ui, "Small diameter", "ProngSmallDiameter", row.prong_params.small_diameter_mm, 0.1..=row.prong_params.large_diameter_mm.max(0.1), " mm", action);
                builder_number(ui, "Small height", "ProngSmallHeight", row.prong_params.small_height_mm, 0.1..=10.0, " mm", action);
            }
            egui::CollapsingHeader::new("Prong shape").show(ui, |ui| {
                builder_number(ui, "Nudge", "ProngNudge", row.prong_params.nudge, 0.0..=0.5, "", action);
                builder_number(ui, "Fillet", "ProngFillet", row.prong_params.fillet, 0.0..=1.0, "", action);
                builder_number(ui, "Taper", "ProngTaper", row.prong_params.taper, -0.5..=0.5, "", action);
                builder_number(ui, "Rotate", "ProngRotate", row.prong_params.rotate_deg, -180.0..=180.0, "°", action);
            });
        });
    }
    egui::CollapsingHeader::new("Gem and taper").default_open(true).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Round Gem").clicked() { builder_option(action, "ObjectType", "RoundGem"); }
            if ui.button("Select Gem…").clicked() { *action = Some(GemBuilderAction::Pick(GemBuilderPick::Gem)); }
            if ui.selectable_label(row.sphere, "Sphere").clicked() { builder_option(action, "ObjectType", "Sphere"); }
            if ui.button("Object…").clicked() { *action = Some(GemBuilderAction::Pick(GemBuilderPick::PatternObject)); }
            if ui.button("Use selected objects").clicked() { builder_option(action, "ObjectType", "Object"); }
            if ui.button("Browser…").clicked() { *action = Some(GemBuilderAction::BrowseObjects); }
        });
        ui.label(if !row.object_sources.is_empty() { format!("{} pattern object(s)", row.object_sources.len()) } else if row.sphere { "Sphere".to_owned() } else {
            format!("{} · {}", session.spec.shape.label(), session.spec.cut.label())
        });
        builder_flag(ui, "Taper Gems", "TaperGems", session.end_spec.is_some(), action);
        builder_flag(ui, "Taper Spacing", "TaperSpacing", row.taper_gap, action);
        if let Some(material) = material_picker(ui, &session.material) {
            builder_option(action, "Material", material);
        }
    });
    egui::CollapsingHeader::new("Orientation").show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label("Culet");
            if ui.selectable_label(!row.toward_origin && row.guide.is_none(), "Down").clicked() {
                builder_option(action, "CuletDir", "Down");
            }
            if ui.selectable_label(row.toward_origin, "F4").clicked() {
                builder_option(action, "CuletDir", "F4");
            }
            if ui.selectable_label(row.guide.is_some(), "Object…").clicked() {
                *action = Some(GemBuilderAction::Pick(GemBuilderPick::CuletGuide));
            }
        });
        if row.guide.is_some() { ui.label(object_label(document, row.guide)); }
        ui.horizontal_wrapped(|ui| {
            builder_flag(ui, "Flip", "Flip", row.flipped, action);
            builder_flag(ui, "Gem Tops", "GemTops", row.tops, action);
        });
    });
    if !session.builder_styles.is_empty() {
        egui::ComboBox::from_id_salt("gem-curve-styles").selected_text("Gem Styles").show_ui(ui, |ui| {
            for style in &session.builder_styles {
                ui.horizontal(|ui| {
                    let (rect, image) = ui.allocate_exact_size(egui::vec2(30., 30.), egui::Sense::click());
                    if let Ok(record) = style.apply(&om9_core::gem::GemRecord::new(session.spec.clone())) {
                        let span = record.spec.length_mm.max(record.spec.width_mm) as f32;
                        if span > 0. { paint_loader_outline(ui.painter(), &loader_outline(&record.spec), rect.center(), 24. / span, false); }
                    }
                    if ui.selectable_label(false, &style.name).clicked() || image.clicked() {
                        builder_option(action, "Style", &style.name);
                        ui.close();
                    }
                });
            }
        });
    }
}

fn surface_builder_ui(
    ui: &mut egui::Ui,
    document: &Document,
    session: &GemPlacementSession,
    reference_count: usize,
    action: &mut Option<GemBuilderAction>,
) {
    egui::CollapsingHeader::new("Placement").default_open(true).show(ui, |ui| {
        builder_field_selector(ui, &[
            field(Illustration::Angle, "Angle", "Angle", session.surface_params.rotation_deg, -180.0..=180.0, "°"),
            field(Illustration::Offset, "Vertical Offset", "VerticalOffset", session.surface_params.z_offset_mm, -5.0..=5.0, " mm"),
            field(Illustration::Scale, "Scale", "Scale", session.spec.length_mm, 0.3..=15.0, " mm"),
            field(Illustration::SurfaceSpacing, "Spacing", "Spacing", session.surface_spacing, 0.0..=3.0, " mm"),
        ], 4, action);
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("A −5°").clicked() {
                builder_option(action, "Angle", session.surface_params.rotation_deg - 5.0);
            }
            if ui.small_button("D +5°").clicked() {
                builder_option(action, "Angle", session.surface_params.rotation_deg + 5.0);
            }
            if ui.small_button("W +0.1").clicked() {
                builder_option(action, "VerticalOffset", session.surface_params.z_offset_mm + 0.1);
            }
            if ui.small_button("S −0.1").clicked() {
                builder_option(action, "VerticalOffset", session.surface_params.z_offset_mm - 0.1);
            }
            if ui.small_button("Q −0.1").clicked() {
                builder_option(action, "Scale", (session.spec.length_mm - 0.1).max(0.3));
            }
            if ui.small_button("E +0.1").clicked() {
                builder_option(action, "Scale", (session.spec.length_mm + 0.1).min(15.0));
            }
        });
        ui.horizontal_wrapped(|ui| {
            builder_flag(ui, "Copy", "Copy", session.surface_copy, action);
            builder_flag(ui, "Snap", "Snap", session.surface_snap, action);
            builder_flag(ui, "Flip", "Flip", session.surface_flip, action);
        });
        ui.horizontal_wrapped(|ui| {
            let manual = session.surface_source_id().is_some() && session.grid == 0 && session.builder_pick.is_none();
            if ui.add_enabled(manual, egui::Button::new("Start")).clicked() {
                *action = Some(GemBuilderAction::Option("Start".to_owned()));
            }
            if ui.add_enabled(manual, egui::Button::new("Reset")).clicked() {
                *action = Some(GemBuilderAction::Option("Reset".to_owned()));
            }
            if ui.add_enabled(manual && !session.surface_stations.is_empty(), egui::Button::new("Undo Point")).clicked() {
                *action = Some(GemBuilderAction::Option("Undo".to_owned()));
            }
            if session.grid > 0 && ui.button("Manual placement").clicked() {
                builder_option(action, "Grid", 0);
            }
        });
    });
    egui::CollapsingHeader::new("Gem").show(ui, |ui| {
        egui::ComboBox::from_id_salt("gem-surface-cut").selected_text(session.spec.cut.label()).show_ui(ui, |ui| {
            for cut in GemCut::ALL {
                if ui.selectable_label(cut == session.spec.cut, cut.label()).clicked() {
                    builder_option(action, "Cut", cut.tag());
                }
            }
        });
        egui::ComboBox::from_id_salt("gem-surface-shape").selected_text(session.spec.shape.label()).show_ui(ui, |ui| {
            for &shape in session.spec.cut.shapes() {
                if ui.selectable_label(shape == session.spec.shape, shape.label()).clicked() {
                    builder_option(action, "Shape", shape.tag());
                }
            }
        });
        if !session.spec.shape.is_round() {
            builder_number(ui, "Width", "Width", session.spec.width_mm, 0.3..=session.spec.length_mm.max(0.3), " mm", action);
        }
        if let Some(material) = material_picker(ui, &session.material) {
            builder_option(action, "Material", material);
        }
        if ui.add_enabled(session.surface_source_id().is_some(), egui::Button::new("Select existing gem…")).clicked() {
            *action = Some(GemBuilderAction::Pick(GemBuilderPick::Gem));
        }
    });
    egui::CollapsingHeader::new("Guides").show(ui, |ui| {
        picker_row(
            ui, "Guide curve",
            object_label(document, session.curves.first().map(|(id, _)| *id)),
            GemBuilderPick::SurfaceGuide, session.surface_source_id().is_some(), action,
        );
        if !session.curves.is_empty() {
            builder_flag(ui, "Constrain to curve", "Curve", session.surface_curve, action);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Reference gems: {reference_count}"));
            if ui.add_enabled(session.surface_source_id().is_some(), egui::Button::new("Add gem…")).clicked() {
                *action = Some(GemBuilderAction::Pick(GemBuilderPick::ReferenceGem));
            }
            if !session.surface_guides.is_empty() && ui.small_button("Clear guides").clicked() {
                builder_option(action, "Gems", false);
            }
        });
    });
}

fn loader_ui(ui: &mut egui::Ui, session: &mut GemSession) {
    if !session.custom_styles.is_empty() {
        let mut choice = None;
        let base = session.spec().ok().map(om9_core::gem::GemRecord::new);
        egui::ComboBox::from_id_salt("loader-custom-styles")
            .selected_text("Custom")
            .show_ui(ui, |ui| {
                for style in &session.custom_styles {
                    ui.horizontal(|ui| {
                        let image = base.as_ref().and_then(|record| style.apply(record).ok())
                            .map(|record| select_gem_thumbnail(ui, &record.spec, 44., false).on_hover_text(&style.name).clicked())
                            .unwrap_or(false);
                        if image || ui.selectable_label(false, &style.name).clicked() { choice = Some(style.name.clone()); }
                    });
                }
            });
        if let Some(name) = choice && let Err(error) = session.load_custom_style(&name) {
            ui.label(error.to_string());
        }
    }
    let cut_index = GemCut::ALL.iter().position(|cut| *cut == session.cut).unwrap_or(0);
    let mut cut = session.cut;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new("Cut type").strong().color(super::theme::TITLE));
        if ui.button("<").on_hover_text("Previous cut type").clicked() {
            cut = GemCut::ALL[(cut_index + GemCut::ALL.len() - 1) % GemCut::ALL.len()];
        }
        egui::ComboBox::from_id_salt("om9-gem-cut")
            .selected_text(session.cut.label())
            .show_ui(ui, |ui| {
                for family in GemCut::ALL {
                    ui.selectable_value(&mut cut, family, family.label());
                }
            });
        if ui.button(">").on_hover_text("Next cut type").clicked() {
            cut = GemCut::ALL[(cut_index + 1) % GemCut::ALL.len()];
        }
    });
    if cut != session.cut {
        let shape = if cut.loader_shapes().contains(&session.shape) { session.shape } else { cut.loader_shapes()[0] };
        session.select_loader_asset(cut, shape);
        session.loader_size_picker = false;
    }
    ui.add_enabled(
        session.replace.is_some(),
        egui::Checkbox::new(&mut session.keep_original, "Keep Original Size"),
    );
    let library = gem_library();
    let asset = library.asset(session.shape, session.cut);
    let pages = asset.map_or(1, GemAsset::size_page_count);
    let columns = LOADER_GALLERY_COLUMNS;
    let gap = 4.0;
    let tile_width = ((ui.available_width() - gap * (columns - 1) as f32) / columns as f32)
        .floor()
        .clamp(32.0, 58.0);
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut session.loader_size_picker, false, "Gem Shape");
        if asset.is_some() {
            ui.selectable_value(&mut session.loader_size_picker, true, "Size (mm)");
        }
        if session.loader_size_picker {
            ui.strong(session.shape.label());
            if pages > 1 {
                for page in 1..=pages {
                    ui.selectable_value(&mut session.size_page, page, page.to_string());
                }
            }
        }
    });
    if session.loader_size_picker {
        if let Some(asset) = asset {
            loader_size_dial(ui, session, asset);
        }
    } else {
            egui::Grid::new("om9-gem-shapes").num_columns(columns).spacing([gap, gap]).show(ui, |ui| {
            for (index, &shape) in session.cut.loader_shapes().iter().enumerate() {
                if let Some(asset) = library.asset(shape, session.cut)
                    && let Some(size) = asset.sizes.get(asset.sizes.len() / 2)
                    && loader_gem_tile(
                        ui, asset, size, shape.label(), shape == session.shape,
                        tile_width, (26.0 / size.length_mm.max(size.width_mm)) as f32,
                    ).on_hover_text(&asset.name).clicked()
                {
                    session.select_loader_asset(session.cut, shape);
                    session.size_page = 1;
                    session.loader_size_picker = true;
                }
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
    }
    ui.separator();
    ui.add_enabled_ui(!session.keep_original || session.replace.is_none(), |ui| {
        let columns = if ui.available_width() >= 248.0 { 4 } else { 2 };
        let field_gap = 4.0;
        let field_width = ((ui.available_width() - 4.0 - field_gap * (columns - 1) as f32) / columns as f32)
            .clamp(54.0, 96.0);
        egui::Grid::new("om9-loader-dimensions").num_columns(columns).spacing([field_gap, 4.0]).show(ui, |ui| {
            let round = session.shape.is_round();
            let [length, width, depth] = session.dimensions;
            let axis = if session.loader_corner_to_corner && asset.is_some_and(GemAsset::has_corner_to_corner_sizes) {
                0
            } else {
                1
            };
            let span = session.dimensions[axis];
            let percent = if span > 0.0 { 100.0 * depth / span } else { 0.0 };
            let mut dimensions = [length, width, depth, percent];
            for (index, label) in ["Length", "Width", "Depth", "Depth %"].into_iter().enumerate() {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(label).strong());
                    let value = egui::DragValue::new(&mut dimensions[index]);
                    let value = if index == 3 {
                        value.range(1.0..=1000.0).suffix(" %")
                    } else {
                        value.speed(0.05).suffix(" mm")
                    };
                    let changed = ui.add_sized([field_width, 23.0], value).changed();
                    if changed {
                        if round && index < 2 {
                            dimensions[1 - index] = dimensions[index];
                        }
                        if index == axis || (round && index == 0) || index == 3 {
                            dimensions[2] = dimensions[axis] * dimensions[3] / 100.0;
                        } else if index == 2 && dimensions[axis] > 0.0 {
                            dimensions[3] = 100.0 * dimensions[2] / dimensions[axis];
                        }
                    }
                });
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
            let [length, width, depth, _] = dimensions;
            session.dimensions = [length, width, depth];
        });
    });
    egui::CollapsingHeader::new("Material and body").show(ui, |ui| {
        if let Some(material) = material_picker(ui, &session.material) {
            session.material = material.to_owned();
        }
        ui.horizontal(|ui| {
            ui.label("Body");
            if session.allows_brep() {
                ui.selectable_value(&mut session.brep, true, "B-rep");
                ui.selectable_value(&mut session.brep, false, "Mesh");
            } else {
                ui.label("Mesh");
            }
        });
        ui.add_enabled_ui(!session.keep_original || session.replace.is_none(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Girdle");
                ui.add(egui::DragValue::new(&mut session.girdle_mm).speed(0.01).suffix(" mm"));
                if session.shape.default_corner_ratio() > 0.0 {
                    ui.label("Corner");
                    ui.add(egui::DragValue::new(&mut session.corner_mm).speed(0.02).suffix(" mm"));
                }
            });
        });
    });
}

fn loader_size_dial(ui: &mut egui::Ui, session: &mut GemSession, asset: &GemAsset) {
    use super::theme::{ACCENT, EDGE, INK, SELECTED, TITLE, TOOL_FIELD};
    const MAX_DIAMETER: f32 = 224.0;

    let range = asset.size_page_range(session.size_page);
    let start = range.start;
    let corner_to_corner = asset.has_corner_to_corner_sizes() && session.loader_corner_to_corner;
    let sizes = &asset.sizes_for_axis(corner_to_corner)[range];
    let longest = sizes.iter()
        .map(|size| size.length_mm.max(size.width_mm))
        .fold(1.0_f64, f64::max);
    let width = ui.available_width();
    let diameter = width.min(MAX_DIAMETER);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, diameter), egui::Sense::hover());
    let center = rect.center();
    let radius = diameter * 0.365;
    let target_width = (radius * std::f32::consts::TAU / sizes.len() as f32 * 0.76)
        .min(diameter * 0.15);
    let face_radius = diameter * 0.265;
    let painter = ui.painter().with_clip_rect(rect);
    painter.circle_stroke(center, radius, egui::Stroke::new(1.0, EDGE));
    painter.circle(center, face_radius, TOOL_FIELD, egui::Stroke::new(1.5, ACCENT));
    let toggle_axis = asset.has_corner_to_corner_sizes().then(|| {
        let response = ui.interact(
            egui::Rect::from_center_size(center, egui::Vec2::splat(face_radius * 1.4)),
            ui.make_persistent_id("loader-dial-axis"),
            egui::Sense::click(),
        );
        response.widget_info(|| egui::WidgetInfo::selected(
            egui::WidgetType::Button, ui.is_enabled(), corner_to_corner, "Corner-to-corner sizes",
        ));
        response.on_hover_text(if corner_to_corner {
            "Switch to length and width"
        } else {
            "Switch to corner-to-corner sizes"
        })
        .clicked()
    }).unwrap_or(false);

    let mut hovered_size = None;
    for (offset, size) in sizes.iter().enumerate() {
        let index = start + offset;
        let angle = std::f32::consts::TAU * offset as f32 / sizes.len() as f32 - 1.8;
        let direction = egui::vec2(angle.sin(), -angle.cos());
        let point = center + direction * radius;
        let hit = egui::Rect::from_center_size(point, egui::Vec2::splat(target_width));
        let id = ui.make_persistent_id(("loader-dial-preset", &asset.key, index));
        let response = ui.interact(hit, id, egui::Sense::click());
        let selected = session.dimensions == [size.length_mm, size.width_mm, size.depth_mm];
        let label = size.label();
        response.widget_info(|| egui::WidgetInfo::selected(
            egui::WidgetType::Button, ui.is_enabled(), selected, &label,
        ));
        let visuals = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.has_focus() {
            let fill = if selected { SELECTED } else { visuals.bg_fill };
            painter.rect(hit, visuals.corner_radius, fill, egui::Stroke::new(1.5, ACCENT),
                egui::StrokeKind::Inside);
        } else {
            painter.rect_filled(hit, visuals.corner_radius, ui.visuals().window_fill);
        }
        let span = size.length_mm.max(size.width_mm);
        let extent = target_width * (0.60 + 0.33 * (span / longest) as f32);
        paint_loader_outline(&painter, &loader_preset_outline(ui, asset, size), point, extent / span as f32, selected);
        let caption = format!("{:.2}", size.length_mm);
        let caption = if caption.ends_with('0') { &caption[..caption.len() - 1] } else { &caption };
        painter.text(
            center + direction * (diameter * 0.467), egui::Align2::CENTER_CENTER,
            caption, egui::FontId::proportional(11.0),
            if selected { TITLE } else { INK },
        );
        if response.hovered() {
            hovered_size = Some(size);
        }
        if response.on_hover_text(format!("{} · {label}", asset.name)).clicked() {
            session.select_loader_size(asset, index);
        }
    }

    let hover_spec = hovered_size.filter(|_| !session.keep_original).and_then(|size| asset.spec_for(size).ok());
    if let Some(spec) = hover_spec.or_else(|| session.spec().ok()) {
        let span = spec.length_mm.max(spec.width_mm) as f32;
        let glyph_center = center - egui::vec2(0.0, face_radius * 0.32);
        paint_loader_outline(&painter, &loader_outline(&spec), glyph_center, face_radius * 0.8 / span, true);
        let dimensions = if corner_to_corner {
            format!("{:.2} mm C–C", spec.length_mm)
        } else if spec.shape.is_round() {
            format!("Ø {:.2} mm", spec.length_mm)
        } else {
            format!("{:.2} × {:.2} mm", spec.length_mm, spec.width_mm)
        };
        painter.text(center + egui::vec2(0.0, face_radius * 0.23), egui::Align2::CENTER_CENTER,
            dimensions, egui::FontId::proportional((diameter / 20.0).clamp(9.0, 13.0)), INK);
        let preview_size = GemSize { length_mm: spec.length_mm, width_mm: spec.width_mm, depth_mm: spec.depth_mm() };
        let carat = asset.factory_carat(preview_size, corner_to_corner).or_else(|| {
            let density = material_density(&session.material).unwrap_or(DIAMOND_DENSITY_G_CM3);
            gem_weight(&spec, density).ok().map(|weight| weight.carat)
        });
        if let Some(carat) = carat {
            let digits = if carat < 0.1 { 3 } else { 2 };
            painter.text(center + egui::vec2(0.0, face_radius * 0.56), egui::Align2::CENTER_CENTER,
                format!("≈ {carat:.digits$} ct"), egui::FontId::proportional(12.0), ACCENT);
        }
    }
    if toggle_axis {
        session.toggle_loader_size_axis(asset);
        ui.ctx().request_repaint();
    }
}

fn loader_gem_tile(
    ui: &mut egui::Ui,
    asset: &GemAsset,
    size: &GemSize,
    label: &str,
    selected: bool,
    tile_width: f32,
    scale: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(tile_width, 42.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(
        egui::WidgetType::Button, ui.is_enabled(), selected, label,
    ));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let visuals = ui.style().interact_selectable(&response, selected);
    let painter = ui.painter().with_clip_rect(rect);
    let (fill, border) = if selected {
        (super::theme::SELECTED, egui::Stroke::new(1.5, super::theme::ACCENT))
    } else {
        (visuals.bg_fill, visuals.bg_stroke)
    };
    painter.rect(rect, visuals.corner_radius, fill, border, egui::StrokeKind::Inside);
    let center = egui::pos2(rect.center().x, rect.top() + 15.0);
    paint_loader_outline(&painter, &loader_preset_outline(ui, asset, size), center, scale, selected);
    let color = super::theme::INK;
    let font = egui::FontId::proportional(11.0);
    let caption = painter.layout_no_wrap(label.to_owned(), font.clone(), color);
    let width = rect.width() - 4.0;
    let caption = if caption.size().x > width {
        painter.layout_no_wrap(label.to_owned(), egui::FontId::proportional(font.size * width / caption.size().x), color)
    } else {
        caption
    };
    painter.galley(
        egui::pos2(rect.center().x - caption.size().x * 0.5, rect.bottom() - caption.size().y - 2.0),
        caption,
        color,
    );
    response
}

type LoaderOutline = (Vec<egui::Vec2>, Vec<egui::Vec2>);

fn loader_preset_outline(ui: &egui::Ui, asset: &GemAsset, size: &GemSize) -> LoaderOutline {
    let thumbnail_id = egui::Id::new((
        "loader-gem-outline",
        &asset.key,
        [size.length_mm, size.width_mm, size.depth_mm].map(f64::to_bits),
    ));
    ui.data_mut(|data| {
        data.get_temp::<LoaderOutline>(thumbnail_id).unwrap_or_else(|| {
            let outlines = asset.spec_for(size).map_or_else(|_| LoaderOutline::default(), |spec| loader_outline(&spec));
            data.insert_temp(thumbnail_id, outlines.clone());
            outlines
        })
    })
}

pub(super) fn paint_gem_thumbnail(ui: &mut egui::Ui, spec: &GemSpec, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint_loader_outline(ui.painter(), &loader_outline(spec), rect.center(),
        (size - 8.).max(1.) / spec.length_mm.max(spec.width_mm) as f32, false);
}

pub(super) fn select_gem_thumbnail(ui: &mut egui::Ui, spec: &GemSpec, size: f32, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    paint_loader_outline(ui.painter(), &loader_outline(spec), rect.center(),
        (size - 8.).max(1.) / spec.length_mm.max(spec.width_mm) as f32, selected);
    response
}

fn loader_outline(spec: &GemSpec) -> LoaderOutline {
    let project = |[x, y, _]: [f64; 3]| {
        let (horizontal, vertical) = match spec.shape {
            GemShape::Heart => (x, -y),
            GemShape::Trillion | GemShape::TrillionStraight | GemShape::Triangle => (x, y),
            _ => (y, -x),
        };
        egui::vec2(horizontal as f32, vertical as f32)
    };
    let girdle = girdle_outline(spec).unwrap_or_default().into_iter().map(project).collect();
    let table = if matches!(spec.cut, GemCut::Cabochon | GemCut::Pearl) {
        Vec::new()
    } else {
        table_outline(spec).unwrap_or_default().into_iter().map(project).collect()
    };
    (girdle, table)
}

fn paint_loader_outline(
    painter: &egui::Painter,
    (girdle, table): &LoaderOutline,
    center: egui::Pos2,
    scale: f32,
    selected: bool,
) {
    let to_screen = |point: egui::Vec2| center + point * scale;
    let color = super::theme::INK;
    let line = egui::Stroke::new(1.4, if selected { super::theme::ACCENT } else { color });
    if !table.is_empty() {
        let facet = egui::Stroke::new(0.75, color.gamma_multiply(0.65));
        for (&a, &b) in girdle.iter().zip(table) {
            painter.line_segment([to_screen(a), to_screen(b)], facet);
        }
        painter.add(egui::Shape::closed_line(table.iter().copied().map(to_screen).collect(), line));
    }
    if !girdle.is_empty() {
        painter.add(egui::Shape::closed_line(girdle.iter().copied().map(to_screen).collect(), line));
    }
}

fn custom_ui(ui: &mut egui::Ui, session: &mut GemSession) {
    if session.profile.is_none() {
        ui.colored_label(super::theme::TITLE, "Select a closed planar curve in the viewport.");
        return;
    }
    ui.label(format!(
        "Profile: {} points, closed planar curve",
        session.profile.as_ref().map_or(0, Vec::len)
    ));
    ui.horizontal(|ui| {
        ui.label("Facets");
        ui.add(egui::DragValue::new(&mut session.custom.facet_count).range(3..=128));
    });
    ui.horizontal(|ui| {
        ui.label("Crown angle");
        ui.add(
            egui::DragValue::new(&mut session.custom.crown_angle_deg)
                .speed(0.1)
                .suffix("°"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("Crown height");
        ui.add(
            egui::DragValue::new(&mut session.custom.crown_height_mm)
                .speed(0.02)
                .suffix(" mm"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("Girdle");
        ui.add(
            egui::DragValue::new(&mut session.girdle_mm)
                .speed(0.01)
                .suffix(" mm"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("Pavilion depth");
        ui.add(
            egui::DragValue::new(&mut session.custom.pavilion_depth_mm)
                .speed(0.02)
                .suffix(" mm"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("Pavilion rows");
        ui.add(egui::DragValue::new(&mut session.custom.pavilion_rows).range(0..=6));
    });
    ui.horizontal(|ui| {
        ui.label("Bulge");
        ui.add(
            egui::DragValue::new(&mut session.custom.bulge)
                .speed(0.01)
                .range(0.0..=1.0),
        );
    });
    session.custom.girdle_mm = session.girdle_mm;
    session.dimensions[2] =
        session.custom.crown_height_mm + session.girdle_mm + session.custom.pavilion_depth_mm;
}

/// Fast diamond carat estimate (girdle L × W × depth × shape factor) for live viewport HUDs.
pub(super) fn estimate_carats(spec: &GemSpec) -> f64 {
    let k = match spec.shape {
        GemShape::Emerald | GemShape::Baguette | GemShape::Princess | GemShape::Octagon => 0.0082,
        _ => 0.0061,
    };
    (spec.length_mm * spec.width_mm * spec.depth_mm() * k).max(0.0)
}

/// Paint a compact, non-interactive live readout HUD badge at the bottom-left of a viewport.
pub(super) fn paint_viewport_hud(ui: &egui::Ui, rect: egui::Rect, lines: &[String]) {
    if lines.is_empty() || rect.width() < 160.0 || rect.height() < 90.0 {
        return;
    }
    let painter = ui.painter().with_clip_rect(rect);
    let font = egui::FontId::monospace(11.0);
    let galleys: Vec<_> = lines
        .iter()
        .map(|line| painter.layout_no_wrap(line.clone(), font.clone(), super::theme::INK))
        .collect();
    let max_w = galleys.iter().map(|g| g.size().x).fold(0.0_f32, f32::max);
    let total_h: f32 = galleys.iter().map(|g| g.size().y + 2.0).sum();
    let pad = egui::vec2(8.0, 5.0);
    let box_size = egui::vec2(max_w + pad.x * 2.0, total_h + pad.y * 2.0);
    let origin = egui::pos2(rect.left() + 8.0, rect.top() + 26.0);
    let hud_rect = egui::Rect::from_min_size(origin, box_size);
    if !rect.contains_rect(hud_rect) {
        return;
    }
    painter.rect(
        hud_rect,
        4.0,
        egui::Color32::from_rgba_unmultiplied(18, 30, 26, 210),
        egui::Stroke::new(1.0, super::theme::ACCENT.gamma_multiply(0.75)),
        egui::StrokeKind::Inside,
    );
    let mut y = origin.y + pad.y;
    for galley in galleys {
        let h = galley.size().y + 2.0;
        painter.galley(egui::pos2(origin.x + pad.x, y), galley, super::theme::INK);
        y += h;
    }
}

pub(super) fn count_linear_handle_pub(
    ui: &mut egui::Ui,
    view_id: om9_scene::workspace::ViewId,
    key: &'static str,
    origin: [f64; 3],
    direction: [f64; 3],
    offset: f64,
    current: f64,
    gain: f64,
    color: egui::Color32,
    project: &impl Fn([f64; 3]) -> Option<egui::Pos2>,
    rect: egui::Rect,
) -> Option<String> {
    count_linear_handle(ui, view_id, key, origin, direction, offset, current, gain, color, project, rect)
}

pub(super) fn count_angular_handle_pub(
    ui: &mut egui::Ui,
    view_id: om9_scene::workspace::ViewId,
    key: &'static str,
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    radius: f64,
    current: f64,
    start_angle: f64,
    project: &impl Fn([f64; 3]) -> Option<egui::Pos2>,
    rect: egui::Rect,
) -> Option<String> {
    count_angular_handle(ui, view_id, key, origin, x, y, radius, current, start_angle, project, rect)
}

fn emerald_ui(ui: &mut egui::Ui, session: &mut GemSession) {
    use crate::session::gem::GemBuilderMode;
    ui.horizontal(|ui| {
        ui.selectable_value(&mut session.builder_mode, GemBuilderMode::Size, "Size");
        ui.selectable_value(&mut session.builder_mode, GemBuilderMode::Move, "Move");
        ui.selectable_value(&mut session.builder_mode, GemBuilderMode::Rotate, "Rotate");
        if ui.button("Reset").clicked() {
            session.reset_builder();
        }
    });
    ui.separator();
    match session.builder_mode {
        GemBuilderMode::Size => {
            ui.horizontal(|ui| {
                ui.label("Length");
                ui.add(
                    egui::DragValue::new(&mut session.dimensions[0])
                        .speed(0.05)
                        .suffix(" mm"),
                );
            });
            if session.tool == GemTool::Baguette {
                ui.horizontal(|ui| {
                    ui.label("Width bottom");
                    ui.add(
                        egui::DragValue::new(&mut session.dimensions[1])
                            .speed(0.05)
                            .suffix(" mm"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Width top");
                    ui.add(
                        egui::DragValue::new(&mut session.baguette_width_top_mm)
                            .speed(0.05)
                            .suffix(" mm"),
                    );
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label("Width");
                    ui.add(
                        egui::DragValue::new(&mut session.dimensions[1])
                            .speed(0.05)
                            .suffix(" mm"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Corner");
                    ui.add(
                        egui::DragValue::new(&mut session.corner_mm)
                            .speed(0.02)
                            .suffix(" mm"),
                    );
                });
            }
            ui.horizontal(|ui| {
                ui.label("Depth");
                ui.add(
                    egui::DragValue::new(&mut session.dimensions[2])
                        .speed(0.05)
                        .suffix(" mm"),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Girdle");
                ui.add(
                    egui::DragValue::new(&mut session.girdle_mm)
                        .speed(0.01)
                        .suffix(" mm"),
                );
            });
        }
        GemBuilderMode::Move => {
            ui.label("Move (mm)");
            for (axis, label) in ["X", "Y", "Z"].iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(*label);
                    ui.add(
                        egui::DragValue::new(&mut session.moved[axis])
                            .speed(0.05)
                            .suffix(" mm"),
                    );
                });
            }
        }
        GemBuilderMode::Rotate => {
            ui.label("Rotate (degrees)");
            for (axis, label) in ["X", "Y", "Z"].iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(*label);
                    ui.add(
                        egui::DragValue::new(&mut session.rotation_deg[axis])
                            .speed(0.5)
                            .suffix("°"),
                    );
                });
            }
        }
    }
}

fn positioner_ui(ui: &mut egui::Ui, session: &mut GemSession, add_copy: &mut bool) {
    if session.target.is_none() {
        ui.colored_label(super::theme::TITLE, "Select a gem in the viewport.");
        return;
    }
    ui.label(format!("{} gem(s) selected", session.positioner_targets.len()));
    if ui.button("+ Add copy").clicked() { *add_copy = true; }
    if !session.positioner_snapshots.is_empty() { ui.label(format!("{} copy set(s)", session.positioner_snapshots.len())); }
    ui.label("Move · world (mm)");
    ui.horizontal(|ui| {
        for (axis, label) in ["X", "Y", "Z"].iter().enumerate() {
            ui.label(*label);
            ui.add(egui::DragValue::new(&mut session.moved[axis]).speed(0.05));
        }
    });
    ui.label("Rotate · local (degrees)");
    ui.horizontal(|ui| {
        for (axis, label) in ["X", "Y", "Z"].iter().enumerate() {
            ui.label(*label);
            ui.add(egui::DragValue::new(&mut session.rotation_deg[axis]).speed(0.5));
        }
    });
    ui.horizontal(|ui| {
        ui.label("Scale");
        ui.add(
            egui::DragValue::new(&mut session.scale)
                .speed(0.01)
                .range(0.01..=100.0),
        );
    });
    ui.add_enabled(session.positioner_snapshots.is_empty(), egui::Checkbox::new(&mut session.duplicate, "Duplicate as instance"));
}

#[cfg(test)]
mod preview_tests {
    #[test]
    fn orient_viewport_handler_picks_gem_then_object() {
        use super::*;
        use om9_core::{gem::{GemRecord, GemSpec, build_mesh}, geometry::{Curve, Geometry}, model::{Document, Entity, GEM_EXTENSION_SLOT}};
        use crate::session::{InvocationOrigin, gem_cluster::ORIENT};
        use om9_scene::workspace::ViewId;
        let spec = GemSpec::round(6.5, 3.95).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), GemRecord::new(spec).as_extension().unwrap());
        let gem_id = gem.id;
        let object = Entity::new("line", Geometry::Curve(Curve::Line { start: [6., 0., 0.], end: [10., 0., 0.], domain: [0., 1.] }), None);
        let object_id = object.id;
        let mut document = Document::with_template_tolerance("orient picks");
        document.entities.insert(gem_id, gem);
        document.entities.insert(object_id, object);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(ORIENT, InvocationOrigin::Cmd).unwrap();
        let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let screen = |point| {
            let p = view.camera.project(point, viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let ctx = egui::Context::default();
        let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.))), ..Default::default() };
        let mut output = ctx.run_ui(input(), |ui| app.gem_viewport_click(ui, &view, viewport, screen([0., 0., 0.])).unwrap().unwrap());
        output.textures_delta.clear();
        app.controller.submit("").unwrap();
        let mut output = ctx.run_ui(input(), |ui| app.gem_viewport_click(ui, &view, viewport, screen([8., 0., 0.])).unwrap().unwrap());
        output.textures_delta.clear();
        assert_eq!(app.controller.gem_cluster_session().unwrap().preview_count(), 1);
    }
    #[test]
    fn browser_enter_without_selection_does_not_commit_default_gems() {
        use super::*;
        use crate::session::{InvocationOrigin, gem_placement::ON_CURVE};
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        let row = Entity::new("row", Geometry::Curve(Curve::Line {
            start: [0., 0., 0.], end: [30., 0., 0.], domain: [0., 1.],
        }), None);
        let id = row.id;
        let mut doc = Document::with_template_tolerance("browser enter");
        doc.entities.insert(id, row);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.object_browser_open = true;
        let before = app.controller.document().entities.clone();
        for input in ["", "Apply", "Enter"] {
            app.transcript.set_draft(input);
            app.submit_draft();
            assert_eq!(app.controller.document().entities, before);
            assert!(app.controller.gem_placement_session().is_some());
            assert!(app.object_browser_open);
        }
    }

    #[test]
    fn object_browser_window_shows_catalog_without_mutating_the_document() {
        use super::*;
        use om9_core::model::Document;
        let mut app = MatrixApp::new(Document::with_template_tolerance("library browser")).unwrap();
        let before = app.controller.document().clone();
        app.object_browser_open = true;
        app.object_browser_path = "test library".into();
        app.object_browser_items.push(crate::object_library::LibraryItem::Folder {
            name: "Settings".into(), path: std::path::PathBuf::from("test library/Settings"),
        });
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.object_browser_panel_ui(ui));
        assert!(!output.shapes.is_empty());
        assert!(app.object_browser_open);
        assert_eq!(app.controller.document(), &before);
        output.textures_delta.clear();
    }
    #[test]
    fn object_browser_uses_shared_dock_host_and_closes_with_parent() {
        use super::*;
        use crate::{dock_layout::{DockSide, FloatRect, SectionId}, session::{InvocationOrigin, gem_placement::ON_CURVE}, tool_panel::ToolPanel};
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        let line = Entity::new("curve", Geometry::Curve(Curve::Line { start: [0., 0., 0.], end: [20., 0., 0.], domain: [0., 1.] }), None);
        let id = line.id;
        let mut doc = Document::with_template_tolerance("browser dock");
        doc.entities.insert(id, line);
        let mut app = MatrixApp::new(doc).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.object_browser_open = true;
        app.object_browser_path = "test library".into();
        app.object_browser_items.push(crate::object_library::LibraryItem::Folder { name: "Settings".into(), path: "test library/Settings".into() });
        let before = app.controller.document().entities.clone();
        let panel = ToolPanel::ObjectBrowser;
        let section = SectionId::Tool(panel);
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp| {
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(1280., 800.))), ..Default::default() }, |ui| app.show(ui));
            output.textures_delta.clear();
        };
        frame(&mut app);
        assert!(app.tool_host.active.contains(&panel));
        assert_eq!(ToolPanel::from_key(panel.key()), Some(panel));
        assert!(app.dock_menu_section(section, DockSide::Left)); frame(&mut app);
        assert!(app.dock_menu_section(section, DockSide::Right)); frame(&mut app);
        let json = app.dock.to_json().unwrap();
        let (restored, issues) = crate::dock_layout::DockLayout::from_json(json.as_bytes(), &om9_core::budget::Limits::default()).unwrap();
        assert!(issues.is_empty());
        assert_eq!(restored.section(section).dock, DockSide::Right);
        assert!(app.float_menu_section(section, FloatRect { x: 450., y: 130., width: 340., height: 450. })); frame(&mut app);
        assert!(app.object_browser_open);
        assert_eq!(app.object_browser_items.len(), 1);
        assert_eq!(app.controller.document().entities, before);
        app.controller.gem_placement_cancel(); frame(&mut app);
        assert!(!app.object_browser_open);
        assert!(!app.tool_host.active.contains(&panel));
    }
    #[test]
    fn splop_reference_center_accepts_3d_object_snap() {
        use super::*;
        use crate::session::{InvocationOrigin, gem_placement::{GemBuilderPick, SPLOP}};
        use om9_core::{gem::{GemRecord, GemSpec}, geometry::Geometry, model::{Document, Entity}};
        use om9_scene::{osnap::SnapKind, workspace::ViewId};
        let gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
        let id = gem.id;
        let marker = Entity::new("center marker", Geometry::Point([3., 4., 5.]), None);
        let mut document = Document::with_template_tolerance("splop center snap");
        document.entities.insert(id, gem);
        document.entities.insert(marker.id, marker);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        app.controller.request_gem_builder_pick(GemBuilderPick::SplopCenter).unwrap();
        app.set_snap_override(Some(SnapKind::Point));
        let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        // A real viewport records its camera and rectangle when the snap is hovered.
        app.hover_view = Some(ViewId::LookingDown);
        app.view_rects.insert(ViewId::LookingDown, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.)));
        app.snap_view = Some((ViewId::LookingDown, view.camera.clone(), viewport));
        let screen = view.camera.project([3., 4., 5.], viewport).unwrap().unwrap().screen;
        let position = egui::pos2(screen[0] as f32, screen[1] as f32);
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            app.gem_viewport_click(ui, &view, viewport, position).unwrap().unwrap();
        });
        output.textures_delta.clear();
        let offset = app.controller.gem_placement_session().unwrap().splop_center_offset;
        for (actual, expected) in offset.into_iter().zip([3., 4., 5.]) { assert!((actual - expected).abs() < 1e-6); }
        assert_eq!(app.snap_override(), None);
    }
    #[test]
    fn splop_reference_handles_update_center_and_radius() {
        use super::*;
        use crate::session::{InvocationOrigin, gem_placement::SPLOP};
        use om9_core::{gem::{GemRecord, GemSpec}, model::Document};
        use om9_scene::workspace::ViewId;
        let gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
        let id = gem.id;
        let mut document = Document::with_template_tolerance("splop handles");
        document.entities.insert(id, gem);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        let view_id = ViewId::LookingDown;
        let view = app.controller.workspace.views[&view_id].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events| {
            let input = egui::RawInput { screen_rect: Some(rect), events, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.borrow_mut().gem_splop_handles_ui(ui, view_id, &view, viewport, rect));
            output.textures_delta.clear();
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        let a = view.camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
        let b = view.camera.project([1., 0., 0.], viewport).unwrap().unwrap().screen;
        let delta = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32) * 0.5;
        for key in ["CenterX", "ReferenceRadius"] {
            frame(vec![]);
            let handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, key)))).unwrap().center();
            frame(vec![egui::Event::PointerMoved(handle), button(handle, true)]);
            frame(vec![egui::Event::PointerMoved(handle + delta)]);
            frame(vec![button(handle + delta, false)]);
        }
        let app = app.borrow();
        let session = app.controller.gem_placement_session().unwrap();
        assert!(session.splop_center_offset[0] > 0.1);
        assert!(session.splop_radii[0] > 1.1);
    }
    use super::*;
    use om9_core::gem::{GemSpec, build_mesh};

    #[test]
    fn object_on_curve_preview_draws_source_geometry() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::ON_CURVE};
        use om9_scene::workspace::ViewId;
        let line = |name, start, end| Entity::new(name, Geometry::Curve(Curve::Line { start, end, domain: [0., 1.] }), None);
        let row = line("row", [-5., 2., 0.], [5., 2., 0.]);
        let object = line("pattern", [-1., 0., 0.], [1., 0., 0.]);
        let ids = [row.id, object.id];
        let mut document = Document::with_template_tolerance("object preview");
        for entity in [row, object] { document.entities.insert(entity.id, entity); }
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[ids[0]]).unwrap();
        app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.controller.select_objects(&[ids[1]]).unwrap();
        app.controller.submit("ObjectType=Object").unwrap();
        let count = app.controller.gem_placement_session().unwrap().preview_count();
        let context = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
        let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let input = egui::RawInput { screen_rect: Some(rect), ..Default::default() };
        let mut output = context.run_ui(input, |ui| app.gem_placement_preview_ui(ui, &view, viewport, rect, false));
        let lines = output.shapes.iter().filter(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == egui::Color32::from_rgb(110, 235, 170))).count();
        assert_eq!(lines, count);
        assert_eq!(app.controller.document().entities.len(), 2);
        output.textures_delta.clear();
    }

    #[test]
    fn basic_curve_size_and_spacing_handles_change_preview_and_undo() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::ON_CURVE};
        use om9_scene::workspace::ViewId;
        let curve = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-10., 0., 0.], end: [10., 0., 0.], domain: [0., 1.],
        }), None);
        let id = curve.id;
        let mut document = Document::with_template_tolerance("basic gem handles");
        document.entities.insert(id, curve);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
            output.textures_delta.clear();
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![]); frame(vec![]);
        let view_id = ViewId::LookingDown;
        for key in ["Size", "Spacing", "EndSize"] {
            if key == "EndSize" { app.borrow_mut().controller.submit("TaperGems=Yes").unwrap(); }
            frame(vec![]);
            let handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, key)))).unwrap().center();
            let before = {
                let app = app.borrow();
                let session = app.controller.gem_placement_session().unwrap();
                match key { "Size" => session.spec.length_mm, "Spacing" => session.curve_row.gap,
                    _ => session.end_spec.as_ref().unwrap().length_mm }
            };
            let direction = {
                let app = app.borrow();
                let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
                let rect = app.view_rects[&view_id];
                let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
                let camera = &app.controller.workspace.views[&view_id].camera;
                let point = station.point;
                let next = std::array::from_fn(|i| point[i] + station.transform.0[i][0]);
                let a = camera.project(point, viewport).unwrap().unwrap().screen;
                let b = camera.project(next, viewport).unwrap().unwrap().screen;
                egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized()
            };
            let target = handle + direction * 6.0;
            frame(vec![egui::Event::PointerMoved(handle), button(handle, true)]);
            frame(vec![egui::Event::PointerMoved(target)]);
            frame(vec![button(target, false)]);
            let app = app.borrow();
            let session = app.controller.gem_placement_session().unwrap();
            let after = match key { "Size" => session.spec.length_mm, "Spacing" => session.curve_row.gap,
                _ => session.end_spec.as_ref().unwrap().length_mm };
            assert!(after > before, "{key}: {before} -> {after}");
        }
        frame(vec![]);
        let roll = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-angle-rect", view_id as u8, "Roll")))).unwrap().center();
        let center = {
            let app = app.borrow();
            let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let p = app.controller.workspace.views[&view_id].camera.project(station.point, viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let d = roll - center;
        let target = center + egui::vec2(-d.y, d.x);
        frame(vec![egui::Event::PointerMoved(roll), button(roll, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        assert!(app.borrow().controller.gem_placement_session().unwrap().params.rotation_deg.abs() > 45.0);
        frame(vec![]);
        let side = ViewId::ThroughFinger;
        let z_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", side as u8, "ZOffset")))).unwrap().center();
        let (before_z, z_target) = {
            let app = app.borrow();
            let session = app.controller.gem_placement_session().unwrap();
            let station = &session.plans[0].stations[0];
            let rect = app.view_rects[&side];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let camera = &app.controller.workspace.views[&side].camera;
            let next = std::array::from_fn(|i| station.point[i] + station.axis[i]);
            let a = camera.project(station.point, viewport).unwrap().unwrap().screen;
            let b = camera.project(next, viewport).unwrap().unwrap().screen;
            let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
            (session.params.z_offset_mm, z_handle + direction * 6.0)
        };
        frame(vec![egui::Event::PointerMoved(z_handle), button(z_handle, true)]);
        frame(vec![egui::Event::PointerMoved(z_target)]);
        frame(vec![button(z_target, false)]);
        assert!(app.borrow().controller.gem_placement_session().unwrap().params.z_offset_mm > before_z);
        let mut app = app.borrow_mut();
        let preview: Vec<_> = app.controller.gem_placement_session().unwrap().plans[0].stations.iter().map(|s| s.transform).collect();
        app.controller.submit("").unwrap();
        assert!(app.controller.document().entities.len() > 1);
        for transform in preview {
            assert!(app.controller.document().entities.values().any(|entity| entity.id != id && entity.placement == transform));
        }
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn multi_builder_is_mounted_before_curve_selection() {
        use crate::{session::{InvocationOrigin, gem_placement::ON_CURVE_MULTI}, tool_panel::ToolPanel};
        let document = om9_core::model::Document::with_template_tolerance("multi panel");
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        let tool = ToolPanel::Placement(GemPlacementTool::OnCurveMulti);
        assert!(app.tool_host.active.contains(&tool));
        assert!(app.tool_host.drawn.contains(&tool));
        assert!(app.controller.gem_placement_needs_target().is_some());
    }

    #[test]
    fn multi_start_handle_drag_updates_preview_and_undo() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::ON_CURVE_MULTI};
        use om9_scene::workspace::ViewId;
        let line = |y| Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5., y, 0.], end: [5., y, 0.], domain: [0., 1.],
        }), None);
        let a = line(0.);
        let b = line(3.);
        let ids = [a.id, b.id];
        let mut document = Document::with_template_tolerance("multi handles");
        document.entities.insert(a.id, a);
        document.entities.insert(b.id, b);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&ids).unwrap();
        app.controller.dispatch(ON_CURVE_MULTI, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("CuletDir=Down").unwrap();
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
            output.textures_delta.clear();
        };
        frame(vec![]); frame(vec![]);
        let view_id = ViewId::LookingDown;
        let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-row-limit-rect", view_id as u8, 0usize)))).unwrap().center();
        let target = {
            let app = app.borrow();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let p = app.controller.workspace.views[&view_id].camera.project([-2., 0., 0.], viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        frame(vec![]);
        let size_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "Size")))).unwrap().center();
        let (before_size, size_target) = {
            let app = app.borrow();
            let station = &app.controller.gem_placement_session().unwrap().plans[0].stations[0];
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let camera = &app.controller.workspace.views[&view_id].camera;
            let point = station.point;
            let next = std::array::from_fn(|i| point[i] + station.transform.0[i][0]);
            let a = camera.project(point, viewport).unwrap().unwrap().screen;
            let b = camera.project(next, viewport).unwrap().unwrap().screen;
            let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
            (station.spec.length_mm, size_handle + direction * 8.0)
        };
        frame(vec![egui::Event::PointerMoved(size_handle), button(size_handle, true)]);
        frame(vec![egui::Event::PointerMoved(size_target)]);
        frame(vec![button(size_target, false)]);
        frame(vec![]);
        let row_handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "RowSpacing")))).unwrap().center();
        let (before_spacing, row_target) = {
            let app = app.borrow();
            let session = app.controller.gem_placement_session().unwrap();
            let first = &session.plans[0].stations[0];
            let other = &session.plans[1].stations[0];
            let separation: [f64; 3] = std::array::from_fn(|i| other.point[i] - first.point[i]);
            let along = (0..3).map(|i| separation[i] * first.tangent[i]).sum::<f64>();
            let delta: [f64; 3] = std::array::from_fn(|i| separation[i] - along * first.tangent[i]);
            let length = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
            let point = first.point;
            let next = std::array::from_fn(|i| point[i] + delta[i] / length);
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let camera = &app.controller.workspace.views[&view_id].camera;
            let a = camera.project(point, viewport).unwrap().unwrap().screen;
            let b = camera.project(next, viewport).unwrap().unwrap().screen;
            let direction = egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32).normalized();
            (session.multi_row_spacing, row_handle + direction * 6.0)
        };
        frame(vec![egui::Event::PointerMoved(row_handle), button(row_handle, true)]);
        frame(vec![egui::Event::PointerMoved(row_target)]);
        frame(vec![button(row_target, false)]);
        let mut app = app.borrow_mut();
        let session = app.controller.gem_placement_session().unwrap();
        assert!((session.curve_row.start - 30.0).abs() < 0.1);
        assert!((session.plans[0].range[0] - 3.0).abs() < 0.02);
        assert!(session.spec.length_mm > before_size);
        assert!(session.multi_row_spacing > before_spacing);
        app.controller.submit("").unwrap();
        assert!(app.controller.document().entities.len() > 2);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 2);
    }

    #[test]
    fn advanced_start_handle_drag_updates_preview_and_undo() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
        use om9_scene::workspace::ViewId;
        let path = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5., 0., 0.], end: [5., 0., 0.], domain: [0., 1.],
        }), None);
        let id = path.id;
        let mut document = Document::with_template_tolerance("advanced handles");
        document.entities.insert(id, path);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("CuletDir=Down").unwrap();
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280., 800.))), focused: true, events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
            output.textures_delta.clear();
        };
        frame(vec![]); frame(vec![]);
        let view_id = ViewId::LookingDown;
        let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-row-limit-rect", view_id as u8, 0usize)))).unwrap().center();
        let target = {
            let app = app.borrow();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let p = app.controller.workspace.views[&view_id].camera.project([-2., 0., 0.], viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        let mut app = app.borrow_mut();
        let session = app.controller.gem_placement_session().unwrap();
        assert!((session.curve_row.start - 30.0).abs() < 0.1);
        assert!((session.plans[0].range[0] - 3.0).abs() < 0.02);
        app.controller.submit("").unwrap();
        assert!(app.controller.document().entities.len() > 1);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn gem_control_pave_refresh_then_guide_move_updates_all_children() {
        use crate::session::{InvocationOrigin, gem_edits::CONTROL, gem_pave::PaveTool};
        use om9_core::{gem_placement::{GemControlBinding, GemControlDirection, GemNorthAxis},
            geometry::Geometry, model::{Document, Entity, Layer, GEM_PAVE_EXTENSION_SLOT, GEM_PAVE_FRAME_SLOT}};
        let mut document = Document::with_template_tolerance("controlled pavé");
        let layer = Layer::preset(om9_core::layers::PresetSlot::new(5).unwrap());
        document.current_layer = Some(layer.id);
        document.layer_order.push(layer.id);
        document.layers.insert(layer.id, layer);
        let surface = Entity::new("surface", Geometry::Surface(om9_core::surface_kernel::plane([0.; 3],
            [1., 0., 0.], [0., 1., 0.], 20., 20., &om9_core::budget::Limits::default()).unwrap()), None);
        let guide = Entity::new("guide", Geometry::Point([25., 25., 10.]), None);
        let (surface_id, guide_id) = (surface.id, guide.id);
        document.entities.insert(surface_id, surface);
        document.entities.insert(guide_id, guide);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[surface_id]).unwrap();
        app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
        app.controller.gem_pave_session_mut().unwrap().brep = false;
        app.controller.submit("").unwrap();
        let feature = om9_core::gem_pave::PaveFeature::from_extension(
            &app.controller.document().entities[&surface_id].extensions[GEM_PAVE_EXTENSION_SLOT]).unwrap();
        let gems = [feature.gems[0].object(), feature.gems[1].object()];
        app.controller.select_objects(&gems).unwrap();
        app.controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
        app.controller.gem_control_set_guides(Some(GemControlBinding { object: guide_id,
            mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
        app.controller.submit("").unwrap();
        app.controller.select_objects(&[surface_id]).unwrap();
        app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
        app.controller.gem_pave_session_mut().unwrap().brep = false;
        app.controller.gem_pave_refresh().unwrap();
        app.controller.submit("").unwrap();
        let before = app.controller.document().clone();
        app.controller.select_objects(&[guide_id]).unwrap();
        app.controller.numeric_move([0., 2., 0.]).unwrap();
        assert!(app.controller.join_history_worker_pending());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "pavé control worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let after = app.controller.document().clone();
        for id in gems {
            assert_ne!(before.entities[&id].placement, after.entities[&id].placement);
            let frame = om9_core::gem_pave::PaveGemFrame::from_extension(&after.entities[&id].extensions[GEM_PAVE_FRAME_SLOT]).unwrap();
            assert_eq!(frame.recorded, after.entities[&id].placement);
            let owner = after.history.owner(id).unwrap();
            assert_eq!(after.history.recipes[&owner].state, om9_core::history::EvaluationState::Clean);
        }
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document(), &after);
        app.controller.select_objects(&[surface_id]).unwrap();
        app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
        app.controller.gem_pave_session_mut().unwrap().brep = false;
        app.controller.gem_pave_refresh().unwrap();
        assert!(app.controller.gem_pave_session().unwrap().conflicts.is_empty());
        let layout = app.controller.gem_pave_session().unwrap().layout.as_ref().unwrap();
        for id in gems {
            let station = layout.stations.iter().find(|station| station.gem.is_some_and(|gem| gem.object() == id)).unwrap();
            let expected = after.entities[&id].placement;
            for i in 0..4 { for j in 0..4 { assert!((station.transform.0[i][j] - expected.0[i][j]).abs() < 1e-8); } }
        }
        app.controller.submit("").unwrap();
        for id in gems {
            let owner = app.controller.document().history.owner(id).unwrap();
            assert_eq!(app.controller.document().history.recipes[&owner].state, om9_core::history::EvaluationState::Clean);
        }
    }

    #[test]
    fn gem_control_guide_move_rebuilds_via_workbench_worker() {
        use om9_core::{gem::{GemRecord, GemSpec}, gem_placement::{GemControlBinding, GemControlDirection, GemNorthAxis},
            geometry::Geometry, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_edits::CONTROL};
        let gem = GemRecord::new(GemSpec::round(4., 2.48).unwrap()).entity(None).unwrap();
        let guide = Entity::new("guide", Geometry::Point([4., 1., 0.]), None);
        let other = Entity::new("other guide", Geometry::Point([3., -3., 1.]), None);
        let (gem_id, guide_id) = (gem.id, guide.id);
        let other_id = other.id;
        let mut document = Document::with_template_tolerance("control history worker");
        document.entities.insert(gem_id, gem);
        document.entities.insert(guide_id, guide);
        document.entities.insert(other_id, other);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[gem_id]).unwrap();
        app.controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
        app.controller.gem_control_set_guides(Some(GemControlBinding { object: guide_id,
            mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
        app.controller.submit("").unwrap();
        let path = std::env::temp_dir().join(format!("om9-gem-control-{}.om9", om9_core::identity::ObjectId::new()));
        app.controller.save_archive_for_batch(&path).unwrap();
        let reopened = crate::session::Controller::from_file(&path, om9_core::budget::Limits::default()).unwrap();
        std::fs::remove_file(path).unwrap();
        app = MatrixApp::from_controller(reopened).unwrap();
        assert!(app.controller.document().history.owner(gem_id).is_some());
        let before = app.controller.document().clone();
        app.controller.select_objects(&[guide_id]).unwrap();
        app.controller.numeric_move([0., 2., 0.]).unwrap();
        assert!(app.controller.join_history_worker_pending());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "gem control History worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let after = app.controller.document().clone();
        assert_ne!(before.entities[&gem_id].placement, after.entities[&gem_id].placement);
        assert_eq!(before.entities[&gem_id].geometry, after.entities[&gem_id].geometry);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before);
        app.controller.redo().unwrap();
        assert_eq!(app.controller.document(), &after);
        let mut gesture = om9_core::gumball::Session::begin(app.controller.gumball_pivot().unwrap(), app.controller.gumball_targets(), false).unwrap();
        gesture.drag(om9_core::gumball::Handle::MoveFree, om9_core::gumball::Drag::WorldDelta([0., 1., 0.])).unwrap();
        app.controller.commit_gumball(&gesture, "Move").unwrap();
        assert!(app.controller.join_history_worker_pending());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "gumball History worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_ne!(app.controller.document().entities[&gem_id].placement, after.entities[&gem_id].placement);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &after);
        let owner = app.controller.document().history.owner(gem_id).unwrap();
        app.controller.select_objects(&[gem_id]).unwrap();
        app.controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
        app.controller.gem_control_set_guides(Some(GemControlBinding { object: other_id,
            mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
        app.controller.submit("").unwrap();
        assert_eq!(app.controller.document().history.owner(gem_id), Some(owner));
        let before_move = app.controller.document().clone();
        app.controller.select_objects(&[other_id]).unwrap();
        app.controller.numeric_move([0., 1., 0.]).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "retargeted History worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_ne!(app.controller.document().entities[&gem_id].placement, before_move.entities[&gem_id].placement);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before_move);
        app.controller.select_objects(&[gem_id, other_id]).unwrap();
        let bytes = app.controller.copy_selected_om9().unwrap();
        let copied = app.controller.paste_om9(&bytes).unwrap();
        let copied_gem = *copied.iter().find(|id| matches!(app.controller.document().entities[id].geometry, Geometry::Mesh(_))).unwrap();
        let copied_guide = *copied.iter().find(|id| matches!(app.controller.document().entities[id].geometry, Geometry::Point(_))).unwrap();
        let before_copy_move = app.controller.document().clone();
        app.controller.select_objects(&[copied_guide]).unwrap();
        app.controller.numeric_move([0., 1., 0.]).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            if let Some(result) = app.controller.poll_join_history_worker() { result.unwrap(); break; }
            assert!(std::time::Instant::now() < deadline, "copied History worker timed out");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_ne!(app.controller.document().entities[&copied_gem].placement, before_copy_move.entities[&copied_gem].placement);
        assert_eq!(app.controller.document().entities[&gem_id].placement, before_copy_move.entities[&gem_id].placement);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document(), &before_copy_move);
    }

    #[test]
    fn gem_control_panel_is_mounted_before_selection() {
        use crate::{session::{InvocationOrigin, gem_edits::{CONTROL, GemControlPick}}, tool_panel::ToolPanel};
        let document = om9_core::model::Document::with_template_tolerance("gem control panel");
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        assert!(app.tool_host.active.contains(&ToolPanel::GemControl));
        assert!(app.tool_host.drawn.contains(&ToolPanel::GemControl));
        assert_eq!(ToolPanel::from_key(ToolPanel::GemControl.key()), Some(ToolPanel::GemControl));
        assert_eq!(app.controller.gem_edits_session().unwrap().control_pick, Some(GemControlPick::Gems));
    }

    #[test]
    fn gem_update_panel_is_mounted_for_document_scan() {
        use crate::{session::{InvocationOrigin, gem_edits::UPDATE}, tool_panel::ToolPanel};
        use om9_core::{gem::{GemRecord, GemSpec, build_mesh}, geometry::Geometry, model::{Entity, GEM_EXTENSION_SLOT}};
        let stored = GemSpec::round(6., 3.72).unwrap();
        let stale = GemSpec::round(4., 2.48).unwrap();
        let mut entity = Entity::new("stale gem", Geometry::Mesh(build_mesh(&stale).unwrap().mesh), None);
        let gem_id = entity.id;
        entity.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(stored).as_extension().unwrap());
        let mut document = om9_core::model::Document::with_template_tolerance("gem update panel");
        document.entities.insert(gem_id, entity);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(UPDATE, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        assert!(app.tool_host.active.contains(&ToolPanel::GemUpdate));
        assert!(app.tool_host.drawn.contains(&ToolPanel::GemUpdate));
        assert_eq!(ToolPanel::from_key(ToolPanel::GemUpdate.key()), Some(ToolPanel::GemUpdate));
        assert!(app.controller.gem_edits_session().unwrap().update_scanned);
        assert_eq!(app.controller.gem_edits_session().unwrap().plans[0].target, gem_id);
    }

    #[test]
    fn flow_builder_is_mounted_with_the_selected_target() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::{session::{InvocationOrigin, gem_placement::{COUNT_ON_CURVE, FLOW}}, tool_panel::ToolPanel};
        let line = |y| Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5., y, 0.], end: [5., y, 0.], domain: [0., 1.],
        }), None);
        let source = line(0.);
        let target = line(5.);
        let (source_id, target_id) = (source.id, target.id);
        let mut document = Document::with_template_tolerance("flow panel");
        document.entities.insert(source_id, source);
        document.entities.insert(target_id, target);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[source_id]).unwrap();
        app.controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("Count=1").unwrap();
        app.controller.submit("").unwrap();
        let gem = *app.controller.document().entities.keys().find(|&&id| id != source_id && id != target_id).unwrap();
        app.controller.select_objects(&[gem, target_id]).unwrap();
        app.controller.dispatch(FLOW, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        let tool = ToolPanel::Placement(GemPlacementTool::Flow);
        assert!(app.tool_host.active.contains(&tool));
        assert!(app.tool_host.drawn.contains(&tool));
        assert_eq!(ToolPanel::from_key(tool.key()), Some(tool));
        assert_eq!(app.controller.gem_placement_session().unwrap().preview_count(), 1);
        assert_eq!(app.controller.gem_placement_session().unwrap().target.as_ref().unwrap().0, target_id);
    }

    #[test]
    fn splop_builder_is_mounted_in_the_workbench() {
        use crate::{session::{InvocationOrigin, gem_placement::SPLOP}, tool_panel::ToolPanel};
        let document = om9_core::model::Document::with_template_tolerance("splop panel");
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(SPLOP, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        let tool = ToolPanel::Placement(GemPlacementTool::Splop);
        assert!(app.tool_host.active.contains(&tool));
        assert!(app.tool_host.drawn.contains(&tool));
        assert_eq!(ToolPanel::from_key(tool.key()), Some(tool));
    }

    #[test]
    fn advanced_builder_is_mounted_in_the_workbench() {
        use crate::{session::{InvocationOrigin, gem_placement::ON_CURVE_ADVANCED}, tool_panel::ToolPanel};
        let document = om9_core::model::Document::with_template_tolerance("advanced panel");
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0))), focused: true, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            output.textures_delta.clear();
        }
        let tool = ToolPanel::Placement(GemPlacementTool::OnCurveAdvanced);
        assert!(app.tool_host.active.contains(&tool));
        assert!(app.tool_host.drawn.contains(&tool));
        assert!(app.controller.gem_placement_needs_target().is_some());
    }

    #[test]
    fn list_position_handle_drag_routes_through_full_workbench() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::LIST_ON_CURVE};
        use om9_scene::workspace::ViewId;
        let path = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5.0, 0.0, 0.0], end: [5.0, 0.0, 0.0], domain: [0.0, 1.0],
        }), None);
        let id = path.id;
        let mut document = Document::with_template_tolerance("list workbench");
        document.entities.insert(id, path);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(LIST_ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("Sizes=2,1").unwrap();
        app.controller.submit("CuletDir=Down").unwrap();
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
            let raw = egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
            output.textures_delta.clear();
        };
        frame(vec![]);
        frame(vec![]);
        let view_id = ViewId::LookingDown;
        let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view_id as u8)))).unwrap().center();
        let target = {
            let app = app.borrow();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let p = app.controller.workspace.views[&view_id].camera.project([-2.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        let mut app = app.borrow_mut();
        let session = app.controller.gem_placement_session().unwrap();
        assert!((session.list_position - 30.0).abs() < 0.1);
        assert!((session.plans[0].stations[0].point[0] + 2.0).abs() < 0.02);
        app.controller.submit("").unwrap();
        assert_eq!(app.controller.document().entities.len(), 3);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn count_position_drag_routes_through_full_workbench() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::COUNT_ON_CURVE};
        use om9_scene::workspace::ViewId;
        let path = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5.0, 0.0, 0.0], end: [5.0, 0.0, 0.0], domain: [0.0, 1.0],
        }), None);
        let id = path.id;
        let mut document = Document::with_template_tolerance("count workbench");
        document.entities.insert(id, path);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("CuletDir=Down").unwrap();
        let app = std::cell::RefCell::new(app);
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
            let raw = egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() };
            let mut output = ctx.run_ui(raw, |ui| app.borrow_mut().show(ui));
            output.textures_delta.clear();
        };
        frame(vec![]);
        frame(vec![]);
        let view_id = ViewId::LookingDown;
        let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view_id as u8))))
            .expect("position handle on the workbench").center();
        let target = {
            let app = app.borrow();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let view = &app.controller.workspace.views[&view_id];
            let p = view.camera.project([3.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
            egui::pos2(p[0] as f32, p[1] as f32)
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        frame(vec![]);
        let size = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "Size"))))
            .expect("size handle on the workbench").center();
        let delta = {
            let app = app.borrow();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x as f64, rect.min.y as f64], size: [rect.width() as f64, rect.height() as f64] };
            let camera = &app.controller.workspace.views[&view_id].camera;
            let a = camera.project([0.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
            let b = camera.project([0.5, 0.0, 0.0], viewport).unwrap().unwrap().screen;
            egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32)
        };
        frame(vec![egui::Event::PointerMoved(size), button(size, true)]);
        frame(vec![egui::Event::PointerMoved(size + delta)]);
        frame(vec![button(size + delta, false)]);
        {
            let app = app.borrow();
            let session = app.controller.gem_placement_session().expect("builder remains open");
            assert!((session.count_position - 80.0).abs() < 0.1, "position: {}", session.count_position);
            assert!((session.plans[0].stations[0].point[0] - 3.0).abs() < 0.02);
            assert!((session.spec.length_mm - 3.0).abs() < 0.05, "size: {}", session.spec.length_mm);
        }
        let mut app = app.borrow_mut();
        app.controller.submit("").unwrap();
        let gem = app.controller.document().entities.values().find_map(|entity|
            om9_core::gem::gem_record(entity).map(|record| (entity, record))).unwrap();
        assert!((gem.0.placement.point([0.0; 3]).unwrap()[0] - 3.0).abs() < 0.02);
        assert!((gem.1.spec.length_mm - 3.0).abs() < 0.05);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn count_position_handle_drag_updates_preview_and_commit() {
        use om9_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{InvocationOrigin, gem_placement::COUNT_ON_CURVE};
        use om9_scene::workspace::ViewId;
        let curve = Entity::new("curve", Geometry::Curve(Curve::Line {
            start: [-5.0, 0.0, 0.0], end: [5.0, 0.0, 0.0], domain: [0.0, 1.0],
        }), None);
        let id = curve.id;
        let mut document = Document::with_template_tolerance("count handle");
        document.entities.insert(id, curve);
        let mut app = MatrixApp::new(document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
        app.controller.submit("CuletDir=Down").unwrap();
        let view_id = ViewId::LookingDown;
        let view = app.controller.workspace.views[&view_id].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
        let target = view.camera.project([3.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        let target = egui::pos2(target[0] as f32, target[1] as f32);
        let ctx = egui::Context::default();
        let mut frame = |events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(rect), events, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| app.gem_count_handles_ui(ui, view_id, &view, viewport, rect));
            output.textures_delta.clear();
        };
        frame(vec![]);
        let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-position-rect", view_id as u8)))).unwrap().center();
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
        frame(vec![egui::Event::PointerMoved(target)]);
        frame(vec![button(target, false)]);
        frame(vec![]);
        let size = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "Size")))).unwrap().center();
        let a = view.camera.project([0.0, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        let b = view.camera.project([0.5, 0.0, 0.0], viewport).unwrap().unwrap().screen;
        let end = size + egui::vec2((b[0] - a[0]) as f32, (b[1] - a[1]) as f32);
        frame(vec![egui::Event::PointerMoved(size), button(size, true)]);
        frame(vec![egui::Event::PointerMoved(end)]);
        frame(vec![button(end, false)]);
        drop(frame);
        let session = app.controller.gem_placement_session().unwrap();
        assert!((session.count_position - 80.0).abs() < 0.1, "position: {}", session.count_position);
        assert!((session.spec.length_mm - 3.0).abs() < 0.05, "size: {}", session.spec.length_mm);
        assert!((session.plans[0].stations[0].point[0] - 3.0).abs() < 0.02);
        app.controller.submit("").unwrap();
        let gem = app.controller.document().entities.values().find_map(|entity|
            om9_core::gem::gem_record(entity).map(|record| (entity, record))).unwrap();
        assert!((gem.0.placement.point([0.0; 3]).unwrap()[0] - 3.0).abs() < 0.02);
        assert!((gem.1.spec.length_mm - 3.0).abs() < 0.05);
        app.controller.undo().unwrap();
        assert_eq!(app.controller.document().entities.len(), 1);
    }

    #[test]
    fn count_linear_handles_map_screen_drag_to_parameter_change() {
        use om9_scene::workspace::ViewId;
        for key in ["Spacing", "YOffset", "ZOffset", "EndSize", "EndYOffset", "EndZOffset"] {
            let ctx = egui::Context::default();
            let result = std::cell::RefCell::new(None);
            let frame = |events: Vec<egui::Event>| {
                let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0));
                let input = egui::RawInput { screen_rect: Some(rect), events, ..Default::default() };
                let mut output = ctx.run_ui(input, |ui| {
                    let project = |p: [f64; 3]| Some(egui::pos2(200.0 + 10.0 * p[0] as f32, 200.0 - 10.0 * p[1] as f32));
                    if let Some(value) = count_linear_handle(ui, ViewId::LookingDown, key, [0.0; 3], [1.0, 0.0, 0.0], 0.0,
                        2.0, 1.0, egui::Color32::WHITE, &project, rect) { *result.borrow_mut() = Some(value); }
                });
                output.textures_delta.clear();
            };
            let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
                pressed, modifiers: egui::Modifiers::NONE };
            frame(vec![]);
            let start = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", ViewId::LookingDown as u8, key)))).unwrap().center();
            let end = start + egui::vec2(20.0, 0.0);
            frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
            frame(vec![egui::Event::PointerMoved(end)]);
            frame(vec![button(end, false)]);
            let emitted = result.borrow().clone().expect("drag emits a parameter");
            let (name, value) = emitted.split_once('=').unwrap();
            assert_eq!(name, key);
            assert!((value.parse::<f64>().unwrap() - 4.0).abs() < 1e-6);
        }
    }

    #[test]
    fn count_rotation_handles_map_a_quarter_turn_to_90_degrees() {
        use om9_scene::workspace::ViewId;
        for key in ["Roll", "Tilt"] {
            let ctx = egui::Context::default();
            let result = std::cell::RefCell::new(None);
            let frame = |events: Vec<egui::Event>| {
                let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0));
                let input = egui::RawInput { screen_rect: Some(rect), events, ..Default::default() };
                let mut output = ctx.run_ui(input, |ui| {
                    let project = |p: [f64; 3]| Some(egui::pos2(200.0 + 40.0 * p[0] as f32, 200.0 - 40.0 * p[1] as f32));
                    if let Some(value) = count_angular_handle(ui, ViewId::LookingDown, key, [0.0; 3], [1.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0], 1.0, 0.0, 0.0, &project, rect) { *result.borrow_mut() = Some(value); }
                });
                output.textures_delta.clear();
            };
            let start = egui::pos2(240.0, 200.0);
            let end = egui::pos2(200.0, 160.0);
            let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
                pressed, modifiers: egui::Modifiers::NONE };
            frame(vec![]);
            frame(vec![egui::Event::PointerMoved(start), button(start, true)]);
            frame(vec![egui::Event::PointerMoved(end)]);
            frame(vec![button(end, false)]);
            let emitted = result.borrow().clone().expect("drag emits an angle");
            let (name, value) = emitted.split_once('=').unwrap();
            assert_eq!(name, key);
            assert!((value.parse::<f64>().unwrap() - 90.0).abs() < 1e-4);
        }
    }

    #[test]
    fn count_catalog_draws_shape_and_size_galleries() {
        let ctx = egui::Context::default();
        let spec = GemSpec::round(2.0, 1.3).unwrap();
        for sizes in [false, true] {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(320.0, 500.0))), ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| {
                let id = ui.id().with("gem-count-picker-state");
                ui.data_mut(|data| data.insert_temp(id, (GemCut::Diamond, GemShape::Oval, 1usize, sizes)));
                assert!(gem_count_catalog_ui(ui, &spec).is_none());
            });
            assert!(output.shapes.len() > 20, "the gallery includes gemstone illustrations");
            output.textures_delta.clear();
        }
    }

    #[test]
    fn advanced_catalog_pointer_choices_update_preview() {
        use om9_core::{budget::Limits, geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{Controller, InvocationOrigin, gem_placement::ON_CURVE_ADVANCED};
        let path = Entity::new("path", Geometry::Curve(Curve::Line {
            start: [0.; 3], end: [100., 0., 0.], domain: [0., 1.],
        }), None);
        let id = path.id;
        let mut document = Document::with_template_tolerance("advanced catalog click");
        document.entities.insert(id, path);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(ON_CURVE_ADVANCED, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        let mut frame = |events: Vec<egui::Event>| {
            let spec = controller.gem_placement_session().unwrap().spec.clone();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO,
                egui::vec2(320., 500.))), events, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| {
                if let Some(spec) = gem_count_catalog_ui(ui, &spec) { controller.gem_count_set_shape(spec).unwrap(); }
            });
            output.textures_delta.clear();
        };
        let click = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
            pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![]);
        let oval = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-shape-rect", "Oval")))).unwrap().center();
        frame(vec![egui::Event::PointerMoved(oval), click(oval, true)]);
        frame(vec![click(oval, false)]); frame(vec![]);
        let size = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-size-rect", 0usize)))).unwrap().center();
        frame(vec![egui::Event::PointerMoved(size), click(size, true)]);
        frame(vec![click(size, false)]);
        drop(frame);
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.spec.shape, GemShape::Oval);
        assert!(session.plans[0].stations.iter().all(|station| station.spec.shape == GemShape::Oval));
    }

    #[test]
    fn count_catalog_pointer_choices_update_the_real_preview() {
        use om9_core::{budget::Limits, geometry::{Curve, Geometry}, model::{Document, Entity}};
        use crate::session::{Controller, InvocationOrigin, gem_placement::COUNT_ON_CURVE};
        let path = Entity::new("path", Geometry::Curve(Curve::Line {
            start: [0.0; 3], end: [100.0, 0.0, 0.0], domain: [0.0, 1.0],
        }), None);
        let id = path.id;
        let mut document = Document::with_template_tolerance("catalog click");
        document.entities.insert(id, path);
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(COUNT_ON_CURVE, InvocationOrigin::Cmd).unwrap();
        let ctx = egui::Context::default();
        let mut frame = |events: Vec<egui::Event>| {
            let spec = controller.gem_placement_session().unwrap().spec.clone();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO, egui::vec2(320.0, 500.0))), events, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| {
                if let Some(spec) = gem_count_catalog_ui(ui, &spec) {
                    controller.gem_count_set_shape(spec).unwrap();
                }
            });
            output.textures_delta.clear();
        };
        frame(vec![]);
        let oval = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-shape-rect", "Oval")))).unwrap().center();
        let click = |pos, pressed| egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(oval), click(oval, true)]);
        frame(vec![click(oval, false)]);
        frame(vec![]);
        let size = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-size-rect", 0usize)))).unwrap().center();
        frame(vec![egui::Event::PointerMoved(size), click(size, true)]);
        frame(vec![click(size, false)]);
        drop(frame);
        let session = controller.gem_placement_session().unwrap();
        assert_eq!(session.spec.shape, GemShape::Oval);
        assert_eq!(session.spec.length_mm, 2.0);
        assert!(session.plans[0].stations.iter().all(|station| station.spec.shape == GemShape::Oval));
        controller.submit("").unwrap();
        let gems = controller.document().entities.values().filter(|entity| om9_core::gem::gem_record(entity).is_some()).count();
        assert_eq!(gems, 5);
        controller.undo().unwrap();
        assert_eq!(controller.document().entities.len(), 1);
    }

    fn camera() -> Camera {
        Camera::orthographic([0.0, 0.0, 100.0], [0.0; 3], [0.0, 1.0, 0.0], 20.0).expect("camera")
    }

    fn viewport() -> Viewport {
        Viewport {
            origin: [0.0, 0.0],
            size: [800.0, 600.0],
        }
    }

    #[test]
    fn the_preview_wireframe_covers_the_gem_and_stays_on_screen() {
        let gem = build_mesh(&GemSpec::round(6.0, 4.0).expect("round")).expect("mesh");
        let segments =
            gem_preview_segments(&gem.mesh, &Transform::identity(), &camera(), viewport());
        assert!(!segments.is_empty(), "a closed gem projects visible edges");
        assert!(
            segments.len() >= gem.mesh.faces.len(),
            "one edge per face at minimum"
        );
        for [a, b] in &segments {
            for point in [a, b] {
                assert!(point.x.is_finite() && point.y.is_finite());
                assert!(
                    point.x > -20.0 && point.x < 820.0 && point.y > -20.0 && point.y < 620.0,
                    "projected point stays inside the viewport: {point:?}"
                );
            }
        }
    }

    #[test]
    fn the_preview_follows_its_placement() {
        let gem = build_mesh(&GemSpec::round(6.0, 4.0).expect("round")).expect("mesh");
        let at_origin =
            gem_preview_segments(&gem.mesh, &Transform::identity(), &camera(), viewport());
        let moved = Transform::translation([2.0, 0.0, 0.0]);
        let shifted = gem_preview_segments(&gem.mesh, &moved, &camera(), viewport());
        assert_eq!(shifted.len(), at_origin.len());
        let (a, b) = (at_origin[0][0].x, shifted[0][0].x);
        assert!(
            (b - a - 60.0).abs() < 1.0,
            "2 mm at 30 px/mm shifts the preview by 60 px, got {}",
            b - a
        );
    }
}
