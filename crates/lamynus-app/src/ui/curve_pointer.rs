// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_curve_tools as tools;

impl MatrixApp {
    /// Capture a sketch press in its original pane and command. A plain click
    /// still supports starting a stroke and clicking again to end it.
    pub(super) fn curve_pointer(
        &mut self,
        ui: &egui::Ui,
        id: ViewId,
        response: &egui::Response,
        allowed: bool,
        press_unobstructed: bool,
    ) -> bool {
        let run = self.controller.drawing_session_id();
        if self.curve_stroke.is_some_and(|(r, _, _)| Some(r) != run) {
            self.curve_stroke = None;
        }
        let Some(run) = run else { return false };
        let Some(s) = self.controller.addon_session() else {
            return false;
        };
        let sketch = matches!(
            s.code.as_str(),
            tools::SKETCH | tools::SKETCH_SRF | tools::SKETCH_MESH
        );
        let handles = matches!(
            s.code.as_str(),
            tools::BLEND_ADJ | tools::ARC_BLEND | tools::SEAM
        ) && s.reply.state.get("_handles").is_some();
        let area = matches!(
            s.code.as_str(),
            lamynus_surfaces::DRAPE | lamynus_surfaces::HEIGHTFIELD
        ) && (self.curve_stroke.is_some()
            || s.reply
                .state
                .get("answers")
                .and_then(|v| v.as_array())
                .is_some_and(Vec::is_empty));
        let blend_grips = handles && s.code == tools::BLEND_ADJ;
        let grips = blend_grips ||
            (crate::surface_menu::is_command(&s.code) && s.reply.state.get("_handles").is_some());
        let captured = s.surface_grip;
        if (!sketch && !handles && !area && !grips) || !self.controller.session_wants_point() {
            return false;
        }
        let (press, released, down, pos, focused) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.pointer.interact_pos(),
                i.focused,
            )
        });
        let inside = allowed && focused && pos.is_some_and(|p| response.interact_rect.contains(p));
        let origin = ui.input(|i| i.pointer.press_origin()).or(pos);
        let world = |p: Pos2| {
            let rect = self.view_rects.get(&id)?;
            let viewport = Viewport {
                origin: [rect.left() as f64, rect.top() as f64],
                size: [rect.width() as f64, rect.height() as f64],
            };
            let view = self.controller.workspace.views.get(&id)?;
            view.camera
                .ray([p.x as f64, p.y as f64], viewport)
                .ok()?
                .intersect_plane(view.cplane)
                .ok()
                .flatten()
        };
        let current = self
            .hover
            .filter(|_| self.hover_view == Some(id))
            .or_else(|| pos.and_then(world));
        let initial = if origin == pos {
            current
        } else {
            origin.and_then(world).or(current)
        };
        if self.curve_stroke.is_none()
            && press
            && inside
            && (response.hovered() || press_unobstructed || response.is_pointer_button_down_on())
            && let (Some(point), Some(pos)) = (initial, origin)
        {
            // Hit test in screen pixels, independent of document units, zoom and depth.
            // A grip press is provisional. Only its release changes the command state.
            let result = if grips {
                let k = self.controller.document().page_unit.factor();
                let rect = self.view_rects[&id];
                let viewport = Viewport {
                    origin: [rect.left() as f64, rect.top() as f64],
                    size: [rect.width() as f64, rect.height() as f64],
                };
                let camera = &self.controller.workspace.views[&id].camera;
                let Some((index, _)) = s.reply.state["_handles"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .filter_map(|(index, p)| {
                        let world: Point3 = serde_json::from_value(p.clone()).ok()?;
                        let hit = camera.project(world.map(|v| v / k), viewport).ok()??;
                        let d = pos.distance(Pos2::new(hit.screen[0] as f32, hit.screen[1] as f32));
                        (d <= 10.).then_some((index, d))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                else {
                    return blend_grips;
                };
                self.controller.set_surface_grip(Some((index, false)));
                Ok(())
            } else {
                self.controller.session_point(point)
            };
            if result.is_ok() && self.controller.drawing_session_id() == Some(run) {
                self.curve_stroke = Some((run, id, pos));
                self.release_after_viewport_point(ui.ctx());
            }
            self.feedback(result);
            ui.ctx().request_repaint();
            if !released || self.curve_stroke.is_none() {
                return true;
            }
        }
        let Some((_, view, start)) = self.curve_stroke else {
            // The generic point picker must not turn a miss into a drag.
            return blend_grips && (released || press);
        };
        if view != id {
            return true;
        }
        if !inside || (!down && !released) {
            self.curve_stroke = None;
            self.controller.cancel_addon_session();
            self.transcript.set_draft("");
            return true;
        }
        let captured = captured.or_else(|| self.controller.addon_session()?.surface_grip);
        if let Some(point) = current {
            self.controller.session_hover(point);
        }
        if released {
            self.curve_stroke = None;
            if let Some(point) = current
                && (handles
                    || grips
                    || pos.is_some_and(|p| p.distance(start) > 2.)
                    || response.drag_stopped())
            {
                if let Some((index, _)) = captured {
                    self.controller.set_surface_grip(Some((
                        index,
                        pos.is_some_and(|p| p.distance(start) <= 2.),
                    )));
                }
                let result = if handles || area || grips {
                    self.controller.session_point(point)
                } else {
                    self.controller.submit("")
                };
                if grips {
                    self.controller.set_surface_grip(None);
                }
                self.feedback(result);
                ui.ctx().request_repaint();
            }
        }
        true
    }
}
