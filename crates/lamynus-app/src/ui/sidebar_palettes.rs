// SPDX-License-Identifier: LGPL-2.1-or-later
//! Fixed reference slots for Display, Snaps and Info & Settings. These are
//! presentation adapters only; unimplemented operations remain non-invoking.
use super::*;
use std::borrow::Cow;

pub(super) const DISPLAY: [&str; 11] = [
    "GridON",
    "PreviewCutterON",
    "PreviewShadeON",
    "ShadeSelectedOnlyON",
    "GVGemView_1",
    "GVSurfaceView_1",
    "Dial_Wireframe",
    "Dial_Shaded",
    "Dial_Ghosted",
    "Dial_Tech Shade",
    "Dial_Working Render",
];
pub(super) const SNAP_TOP: [&str; 9] = [
    "ToolsObjectSnapPerpendicularTo",
    "ToolsObjectSnapTangentTo",
    "ToolsObjectSnapIntersection",
    "ToolsObjectSnapPoint",
    "ToolsObjectSnapNear",
    "ToolsObjectSnapQuadrant",
    "ToolsObjectSnapCenter",
    "ToolsObjectSnapMidpoint",
    "ToolsObjectSnapEnd",
];
pub(super) const SNAP_BOTTOM: [&str; 6] = [
    "SnapOnSurface",
    "SnapOnPolysurface",
    "SnapBetween",
    "OrthoSnapON",
    "PlanarSnapON",
    "ProjectSnapON",
];
pub(super) const INFO_TOP: [&str; 11] = [
    "RhinoOptions",
    "ObjectProperties",
    "GVObjectInfo",
    "AllObjectInfo",
    "CommandHistory",
    "ProjectNotes",
    "SuperSelect",
    "RhinoHistoryON",
    "GVHistoryUpdateON",
    "GVHistoryRecordON",
    "InfoSettingsGVClearHistory",
];
pub(super) const INFO_BOTTOM: [&str; 11] = [
    "InfoSettingsViewportTabsToggle",
    "InfoSettingsDisplayProperties",
    "InfoSettingsBoxEdit",
    "InfoSettingsLibraries",
    "InfoSettingsSelectionFilter",
    "RhinoSmartTrackON",
    "InfoSettingsDesignReport",
    "InfoSettingsSmartTargetsGumballON",
    "InfoSettingsGumballAlignment",
    "InfoSettingsRelocateGumball",
    "InfoSettingsGumballON",
];

const REFERENCE_WIDTH: f32 = 296.;

impl MatrixApp {
    pub(super) fn snap_constraint_icon(&mut self, ui: &mut egui::Ui, icon: &str) -> bool {
        let (command, active, help): (&str, bool, Cow<'_, str>) = match icon {
            "GridSnapON" => (
                "GridSnap",
                self.controller.grid_snap(),
                format!(
                    "Grid Snap: round pointer input to the {} mm step",
                    self.controller.grid_snap_step_mm()
                ).into(),
            ),
            "OrthoSnapON" => (
                "Ortho",
                self.controller.ortho(),
                "Ortho: constrain direction from the previous point".into(),
            ),
            "PlanarSnapON" => (
                "Planar",
                self.controller.planar(),
                "Planar: keep points on a plane through the previous point".into(),
            ),
            "ProjectSnapON" => (
                "Project",
                self.controller.project(),
                "Project: project object snaps onto the active input plane".into(),
            ),
            _ => return false,
        };
        if self.icon_toggle(ui, icon, active, &help, true).clicked() {
            let _ = self.apply_snap_command(command);
        }
        true
    }

    fn object_snap_master_button(&mut self, ui: &mut egui::Ui, rect: Rect, scale: f32) {
        let active = self.object_snaps_enabled();
        let response = ui.interact(rect, ui.id().with("object-snaps-master"), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, active, "O-Snap"));
        let (fill, border, mark) = if active {
            (
                Color32::from_rgb(31, 66, 96),
                super::theme::SNAP_ON,
                Color32::from_rgb(213, 231, 255),
            )
        } else {
            (
                Color32::from_rgb(24, 36, 48),
                Color32::from_rgb(72, 99, 121),
                Color32::from_rgb(163, 183, 201),
            )
        };
        let radius = 4. * scale;
        let painter = ui.painter();
        let fill = if response.hovered() { fill.gamma_multiply(1.22) } else { fill };
        painter.rect_filled(rect, radius, fill);
        painter.rect_stroke(rect.shrink(0.5), radius, Stroke::new(1.2, border), egui::StrokeKind::Inside);

        let state = rect.center();
        let stroke = Stroke::new(2.2 * scale, mark);
        if active {
            let offset = Vec2::new(0., 4.2 * scale);
            painter.line_segment([state - offset, state + offset], stroke);
        } else {
            painter.circle_stroke(state, 4. * scale, stroke);
        }
        #[cfg(test)]
        ui.ctx().data_mut(|data| data.insert_temp(egui::Id::new("lamynus-snap-master-hit"), rect));
        // The O-Snap master is a rectangular checkbox. Record the
        // square glyph bounds separately from its larger click target.
        let glyph = Rect::from_center_size(rect.center(), Vec2::splat(rect.height().min(rect.width())));
        match self.icon_column {
            IconColumn::Left => self.rail_icon_rects.push(glyph),
            IconColumn::Right => self.right_dock_icon_rects.push(glyph),
            IconColumn::None => {}
        }

        let response = response.on_hover_text(if active {
            "O-Snap on. Right-click for options."
        } else {
            "O-Snap off. Right-click for options."
        });
        if response.clicked() {
            self.set_object_snaps_enabled(!active);
        }
        response.context_menu(|ui| {
            let enabled = self.snap_state.settings.apparent_intersections;
            if ui.selectable_label(enabled, "Snap to apparent intersections").clicked() {
                let _ = self.apply_snap_command("ApparentIntersections");
                ui.close();
            }
        });
    }

    pub(super) fn inline_display_options(&self, ui: &egui::Ui) -> bool {
        let state = self.dock.section(SectionId::Display);
        self.dock.menu_layout == crate::dock_layout::MenuLayout::Compact
            && state.dock == DockSide::Left && !state.collapsed && ui.available_width() >= 218.
    }

    pub(super) fn display_options(&mut self, ui: &mut egui::Ui, detail_rect: Rect, mode_rect: Rect) {
        use crate::viewport_menu::{ENTRIES, MenuAction};
        let active = self.controller.workspace.active;
        let mode = self.controller.workspace.views[&active].mode;
        let presets = ENTRIES.iter().filter_map(|entry| match entry.action {
            Some(action @ MenuAction::Preset(_)) => Some((entry.label, action)),
            _ => None,
        });
        let selected = presets.clone().find(|(_, action)| action.is_checked(mode));
        let rect = mode_rect;
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("display-mode").max_rect(rect));
        self.options.section_paint(SectionId::Display).apply(&mut child);
        child.spacing_mut().interact_size.y = rect.height();
        child.add_enabled_ui(!self.controller.is_running(), |ui| {
            egui::ComboBox::from_id_salt("display-mode")
                .selected_text(selected.map_or("", |(label, _)| label))
                .width(rect.width()).truncate()
                .show_ui(ui, |ui| {
                    for (label, action) in presets {
                        let response = ui.add_enabled(
                            action.availability().is_ok(),
                            egui::Button::selectable(action.is_checked(mode), label),
                        );
                        if response.clicked() {
                            let result = self.controller.display_command(label);
                            self.feedback(result);
                            ui.close();
                        }
                    }
                });
        });
        let rect = detail_rect;
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("viewport-detail").max_rect(rect));
        self.options.section_paint(SectionId::Display).apply(&mut child);
        let current = self.controller.viewport_detail();
        let mut requested = current;
        child.spacing_mut().interact_size.y = rect.height();
        child.add_enabled_ui(!self.controller.is_running(), |ui| {
            egui::ComboBox::from_id_salt("viewport-detail")
                .selected_text(current.label()).width(rect.width()).truncate()
                .show_ui(ui, |ui| {
                    for detail in [crate::display::ViewportDetail::Light, crate::display::ViewportDetail::High] {
                        ui.selectable_value(&mut requested, detail, detail.label());
                    }
                });
        });
        #[cfg(feature = "occt-brep")]
        if requested != current {
            match self.controller.request_viewport_detail(requested) {
                Ok(()) => {
                    if !self.controller.viewport_detail_pending() { self.display_preferences.viewport_detail = requested; }
                    self.status.info("Updating viewport detail");
                }
                Err(error) => { self.status.error(&format!("Viewport detail: {error}")); }
            }
        }
    }

    pub(super) fn fixed_sidebar_palette(&mut self, ui: &mut egui::Ui, section: SectionId) {
        let inline = section == SectionId::Display && self.inline_display_options(ui);
        let height = match section {
            SectionId::Display => if inline { 24. } else { 45. },
            SectionId::Snaps | SectionId::InfoSettings => 47.,
            _ => return,
        };
        let scale_x = ui.available_width() / REFERENCE_WIDTH;
        // Wider docks add spacing rather than taller rows, keeping Layers
        // visible in the supported short-window layouts.
        let capacity = scale_x.min(
            (dock_layout::LEFT_RAIL_DEFAULT - dock_layout::LEFT_RAIL_CHROME_PX) / REFERENCE_WIDTH,
        );
        // A live resize must affect these fixed rows as well as generic dock
        // icons. At full size retain their reference capacity and row counts.
        let capacity = if ui.ctx().content_rect().height() <= 500. {
            capacity.min(0.80)
        } else { capacity };
        let scale = (capacity * self.palette_icon_scale())
            .max(18. / 23.)
            .min(capacity);
        // The final icon starts at x=272 on the 296 px reference row.
        // Use the remaining 24 px as a hard limit even on narrow docks.
        let scale = match section {
            SectionId::Snaps | SectionId::InfoSettings => (scale * 1.13).min(scale_x * 24. / 23.),
            _ => scale,
        };
        let (body, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), height * scale),
            Sense::hover(),
        );
        let band = self.options.section_paint(section).band(match section {
            SectionId::Display => theme::DISPLAY,
            SectionId::Snaps => theme::SNAPS,
            SectionId::InfoSettings => theme::INFO,
            _ => return,
        });
        let frame = body.expand2(Vec2::new(0., 1.));
        ui.painter().rect_filled(frame, 3, band.background);
        let style = band.style(ui);
        let slot = |x: f32, y: f32, w: f32, h: f32| {
            Rect::from_min_size(
                body.min + Vec2::new(x * scale_x, y * scale),
                Vec2::new(w * scale_x, h * scale),
            )
        };
        let saved_edge = self.column_icon_edge;
        let mut icon_index = 0;
        let mut icon = |app: &mut Self, key: &str, x: f32, y: f32| {
            let rect = Rect::from_min_size(slot(x, y, 23., 23.).min, Vec2::splat(23. * scale));
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt((section.key(), "icon", icon_index))
                    .style(style.clone())
                    .max_rect(rect),
            );
            icon_index += 1;
            app.column_icon_edge = rect.width();
            if matches!(key, "GridON" | "Dial_Wireframe" | "Dial_Shaded" | "Dial_Ghosted") {
                app.display_icon(&mut child, key);
                return;
            }
            if app.snap_constraint_icon(&mut child, key) {
                return;
            }
            let snap_kind = snap_kind_for_icon(key);
            let toggle = snap_kind.is_some()
                || matches!(
                    key,
                    "SnapOnSurface"
                        | "SnapOnPolysurface"
                        | "RhinoSmartTrackON"
                        | "RhinoHistoryON"
                        | "GVHistoryRecordON"
                        | "GVHistoryUpdateON"
                        | "InfoSettingsGVClearHistory"
                );
            let active = snap_kind.map_or_else(
                || match key {
                    "SnapOnSurface" => app.surface_constraint.as_ref().is_some_and(|constraint| constraint.kind == SurfaceConstraintKind::Surface),
                    "SnapOnPolysurface" => app.surface_constraint.as_ref().is_some_and(|constraint| constraint.kind == SurfaceConstraintKind::Polysurface),
                    "RhinoSmartTrackON" => app.smarttrack_enabled(),
                    "RhinoHistoryON" | "GVHistoryRecordON" => {
                        app.controller.history_record_enabled()
                    }
                    "GVHistoryUpdateON" => app.controller.history_update_enabled(),
                    _ => false,
                },
                |kind| app.snap_enabled(kind) && app.object_snaps_enabled(),
            );
            let response = if toggle {
                let help = snap_kind.map(|kind| kind.tooltip()).unwrap_or(match key {
                    "SnapOnSurface" => "On Surface: left selects once; right selects persistently",
                    "SnapOnPolysurface" => "On Polysurface: left selects once; right selects persistently",
                    _ => key,
                });
                app.icon_toggle(&mut child, key, active, help, section == SectionId::Snaps)
            } else {
                let help = match key {
                    "InfoSettingsGumballON" | "InfoSettingsSmartTargetsGumballON" => {
                        "Gumball snapping: type Gumball Snappy at the command line"
                    }
                    "InfoSettingsGumballAlignment" => {
                        "Gumball settings: axes, Smooth/Snappy, drag strength"
                    }
                    "SnapBetween" => "Between: pick two points and use their midpoint",
                    "CommandHistory" => "Command History (F2)",
                    _ => key,
                };
                let enabled = matches!(key, "InfoSettingsGumballAlignment" | "RhinoOptions" | "SnapBetween" | "CommandHistory");
                app.icon_slot(&mut child, key, enabled, help, None)
            };
            if key == "InfoSettingsGumballAlignment" && response.clicked() {
                app.gumball_settings_open = true;
            }
            if matches!(key, "RhinoOptions" | "CommandHistory") && response.clicked() {
                app.invoke(key, InvocationOrigin::Menu);
            }
            if key == "SnapBetween" && response.clicked() {
                app.begin_between();
            }
            if matches!(key, "SnapOnSurface" | "SnapOnPolysurface") && (response.clicked() || response.secondary_clicked()) {
                let kind = if key == "SnapOnSurface" { SurfaceConstraintKind::Surface } else { SurfaceConstraintKind::Polysurface };
                app.begin_surface_constraint(kind, response.secondary_clicked());
            }
            if toggle && response.clicked() {
                if let Some(kind) = snap_kind {
                    let on = !app.snap_enabled(kind);
                    app.set_snap_enabled(kind, on);
                    app.status.info(&format!(
                        "{} {}",
                        kind.label(),
                        if on { "on" } else { "off" }
                    ));
                } else {
                    match key {
                        "RhinoSmartTrackON" => {
                            let on = !app.smarttrack_enabled();
                            app.set_smarttrack_enabled(on);
                            app.status.info(if on {
                                "SmartTrack on"
                            } else {
                                "SmartTrack off"
                            });
                        }
                        // Matrix History switches and the per-object clear (`-001`, `-002`, `-004`).
                        "RhinoHistoryON" | "GVHistoryRecordON" => {
                            match app.controller.toggle_history_record() {
                                Ok(message) => {
                                    app.status.info(&message);
                                }
                                Err(error) => {
                                    app.status.error(&format!("{error}"));
                                }
                            }
                        }
                        "GVHistoryUpdateON" => match app.controller.toggle_history_update() {
                            Ok(message) => {
                                app.status.info(&message);
                            }
                            Err(error) => {
                                app.status.error(&format!("{error}"));
                            }
                        },
                        "InfoSettingsGVClearHistory" => {
                            match app.controller.clear_selected_history() {
                                Ok(message) => {
                                    app.status.info(&message);
                                }
                                Err(error) => {
                                    app.status.error(&format!("{error}"));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        };
        match section {
            SectionId::Display => {
                for (i, key) in DISPLAY.iter().enumerate() {
                    let x = if i < 6 {
                        i as f32 * 24.
                    } else {
                        156. + (i - 6) as f32 * 24.
                    };
                    icon(self, key, x, 0.);
                }
            }
            SectionId::Snaps => {
                for (i, key) in SNAP_TOP.iter().enumerate() {
                    icon(self, key, i as f32 * 27., 0.);
                }
                for (i, key) in SNAP_BOTTOM.iter().enumerate() {
                    icon(self, key, i as f32 * 27., 24.);
                }
                icon(self, "GridSnapON", 272., 24.);
                self.object_snap_master_button(ui, slot(244., 0., 51., 23.), scale);
            }
            SectionId::InfoSettings => {
                for (row, keys) in [INFO_TOP, INFO_BOTTOM].iter().enumerate() {
                    for (i, key) in keys.iter().enumerate() {
                        let x = if i < 7 {
                            i as f32 * 26.
                        } else {
                            194. + (i - 7) as f32 * 26.
                        };
                        icon(self, key, x, row as f32 * 24.);
                    }
                }
            }
            _ => {}
        }
        self.column_icon_edge = saved_edge;
        match section {
            SectionId::Display => {
                if !inline {
                    self.display_options(ui, slot(0., 28., 152., 16.), slot(156., 28., 119., 16.));
                }
                let track = slot(281., 0., 15., if inline { 23. } else { 44. });
                ui.painter().rect_filled(track, 3, chrome::PANEL_BG);
                ui.painter().rect_stroke(
                    track.shrink(0.5),
                    3,
                    Stroke::new(1., chrome::PANEL_MUTED),
                    egui::StrokeKind::Inside,
                );
                let thumb = if inline { slot(285., 5., 7., 13.) } else { slot(285., 9., 7., 23.) };
                ui.painter().rect_filled(thumb, 2, chrome::PANEL_MUTED);
                ui.interact(track, ui.id().with("display-slider"), Sense::hover())
                    .on_hover_text("Display adjustment — operation unavailable");
            }
            SectionId::Snaps => {}
            _ => {}
        }
        if section == SectionId::Snaps {
            for (i, (label, step)) in [("0.1", 0.1), ("0.25", 0.25), ("0.5", 0.5), ("1.0", 1.0)].iter().enumerate() {
                let rect = slot(160. + i as f32 * 28., 25.5, 26., 20.);
                let mut child = ui.new_child(egui::UiBuilder::new()
                    .id_salt(("grid-step", i)).style(style.clone()).max_rect(rect));
                child.spacing_mut().button_padding = Vec2::new(2. * scale, 0.5 * scale);
                if child.add(egui::Button::new(egui::RichText::new(*label).size(10. * scale))
                    .selected(self.controller.grid_snap_step_mm() == *step).min_size(rect.size()))
                    .on_hover_text(format!("Grid Snap step: {label} mm")).clicked() {
                    self.controller.set_grid_snap_step_mm(*step);
                }
            }
        }
        band.outline(ui, frame);
    }
}

fn snap_kind_for_icon(key: &str) -> Option<lamynus_scene::osnap::SnapKind> {
    use lamynus_scene::osnap::SnapKind;
    Some(match key {
        "ToolsObjectSnapEnd" => SnapKind::End,
        "ToolsObjectSnapMidpoint" => SnapKind::Mid,
        "ToolsObjectSnapCenter" => SnapKind::Center,
        "ToolsObjectSnapQuadrant" => SnapKind::Quadrant,
        "ToolsObjectSnapPoint" => SnapKind::Point,
        "ToolsObjectSnapIntersection" => SnapKind::Intersection,
        "ToolsObjectSnapNear" => SnapKind::Near,
        "ToolsObjectSnapTangentTo" => SnapKind::Tangent,
        "ToolsObjectSnapPerpendicularTo" => SnapKind::Perpendicular,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_ortho_planar_and_smarttrack_palette_slots_toggle_their_state() {
        let context = egui::Context::default();
        let mut app = MatrixApp::new(Document::new("toggle slots")).unwrap();
        let run = |app: &mut MatrixApp, section: SectionId, events: Vec<egui::Event>| {
            app.rail_icon_rects.clear();
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(311., 400.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(295.);
                    app.icon_column = IconColumn::Left;
                    app.fixed_sidebar_palette(ui, section);
                },
            );
            output.textures_delta.clear();
        };
        let click = |app: &mut MatrixApp, section: SectionId, index: usize| {
            run(app, section, vec![]);
            let at = app.rail_icon_rects[index].center();
            run(
                app,
                section,
                vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
            run(
                app,
                section,
                vec![egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        };

        click(&mut app, SectionId::Display, 0);
        assert!(app.controller.workspace.views.values().all(|v| v.grid_hidden));
        click(&mut app, SectionId::Display, 8);
        let active = app.controller.workspace.active;
        assert_eq!(app.controller.workspace.views[&active].mode, lamynus_scene::workspace::DisplayMode::Ghosted);
        assert!(app.controller.workspace.views[&active].grid_hidden);
        click(&mut app, SectionId::Display, 0);
        assert!(app.controller.workspace.views.values().all(|v| !v.grid_hidden));
        assert!(app.snap_enabled(lamynus_scene::osnap::SnapKind::End));
        click(&mut app, SectionId::Snaps, 8);
        assert!(!app.snap_enabled(lamynus_scene::osnap::SnapKind::End));
        assert!(!app.controller.project());
        click(&mut app, SectionId::Snaps, 14);
        assert!(app.controller.project());
        click(&mut app, SectionId::Snaps, 12);
        assert!(app.controller.ortho());
        click(&mut app, SectionId::Snaps, 13);
        assert!(app.controller.planar());
        click(&mut app, SectionId::InfoSettings, 16);
        assert!(!app.smarttrack_enabled());
        click(&mut app, SectionId::InfoSettings, 19);
        assert!(
            app.gumball_settings_open,
            "alignment icon opens the settings menu"
        );
    }

    #[test]
    fn reference_slots_keep_counts_rows_and_group_gaps_at_every_dock_width() {
        for width in [235., 295., 355., 455.] {
            for (section, count, first_row) in [
                (SectionId::Display, 11, 11),
                (SectionId::Snaps, 17, 10),
                (SectionId::InfoSettings, 22, 11),
            ] {
                let mut app = MatrixApp::new(Document::new("fixed palette")).unwrap();
                let context = egui::Context::default();
                let mut output = context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(width + 16., 400.),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        ui.set_width(width);
                        app.icon_column = IconColumn::Left;
                        app.fixed_sidebar_palette(ui, section);
                    },
                );
                output.textures_delta.clear();
                app.rail_icon_rects.sort_by(|a, b| {
                    a.top().total_cmp(&b.top()).then_with(|| a.left().total_cmp(&b.left()))
                });
                let slots = &app.rail_icon_rects;
                assert_eq!(slots.len(), count, "{section:?} at {width}");
                if matches!(section, SectionId::Snaps | SectionId::InfoSettings) {
                    assert!(slots[0].height() >= 19., "{section:?} at {width}: {:?}", slots[0]);
                    for row in [&slots[..first_row], &slots[first_row..]] {
                        assert!(row.windows(2).all(|pair| pair[0].right() <= pair[1].left()));
                    }
                    assert!(slots[first_row].top() > slots[0].bottom());
                }
                let top = slots[0].top();
                assert!(
                    slots[..first_row]
                        .iter()
                        .all(|rect| (rect.top() - top).abs() < 0.01)
                );
                if first_row < count {
                    let bottom = slots[first_row].top();
                    assert!(bottom > top);
                    assert!(
                        slots[first_row..]
                            .iter()
                            .all(|rect| (rect.top() - bottom).abs() < 0.01)
                    );
                }
                let left = slots[0].left();
                for rect in slots {
                    assert!(rect.left() >= left && rect.right() <= left + width + 0.01);
                }
                if section == SectionId::InfoSettings {
                    // The reference has seven icons, a gap, then four in each row.
                    assert!(
                        slots[7].left() - slots[6].right() > slots[1].left() - slots[0].right()
                    );
                    assert!((slots[7].left() - slots[18].left()).abs() < 0.01);
                }
                if section == SectionId::Display {
                    assert!(
                        slots[6].left() - slots[5].right() > slots[1].left() - slots[0].right()
                    );
                }
                if section == SectionId::Snaps {
                    // Grid Snap remains after the four numeric controls, at far right.
                    assert!(slots[16].left() > slots[8].left());
                }
                assert!(!app.controller.is_running());
                assert!(app.controller.document().entities.is_empty());
            }
        }
    }

    #[test]
    fn every_reference_slot_has_an_authored_icon_and_correct_right_hand_groups() {
        for key in DISPLAY
            .iter()
            .chain(SNAP_TOP.iter())
            .chain(SNAP_BOTTOM.iter())
            .chain(INFO_TOP.iter())
            .chain(INFO_BOTTOM.iter())
            .chain(["GridSnapON"].iter())
        {
            assert!(
                crate::icons::icon_name(key).is_some(),
                "missing authored icon: {key}"
            );
        }
        assert_eq!(
            &INFO_TOP[7..],
            &[
                "RhinoHistoryON",
                "GVHistoryUpdateON",
                "GVHistoryRecordON",
                "InfoSettingsGVClearHistory"
            ]
        );
        assert_eq!(
            &INFO_BOTTOM[7..],
            &[
                "InfoSettingsSmartTargetsGumballON",
                "InfoSettingsGumballAlignment",
                "InfoSettingsRelocateGumball",
                "InfoSettingsGumballON"
            ]
        );
    }
}
