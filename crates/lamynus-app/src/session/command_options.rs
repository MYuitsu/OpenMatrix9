// SPDX-License-Identifier: LGPL-2.1-or-later
use super::Controller;
use crate::command_options::{
    Activation, CommandOption, CommandOptionEffect, CommandOptionId, CommandOptionInterface,
    CommandOptionKind as Kind, assign_shortcuts,
};
use crate::polyline_options::{PolylineOptionInterface, PolylineOptionKind};
use lamynus_core::{Error, Result};

// Every existing token provider is registered here, once. A new owner only
// declares its available options and values; rendering and activation stay shared.
type TokenProvider = fn(&Controller) -> Vec<(&'static str, &'static str)>;
pub(super) const PROVIDERS: &[(&str, TokenProvider)] = &[
    ("annotation", Controller::annotation_option_tokens),
    ("measure", Controller::measure_option_tokens),
    ("transform", Controller::transform_option_tokens),
    ("surface_distance", Controller::surface_option_tokens),
    ("curve_pair", Controller::curve_pair_option_tokens),
    ("tween_surface", Controller::tween_surface_option_tokens),
    ("seam", Controller::seam_option_tokens),
    ("extrude_all", Controller::extrude_all_option_tokens),
    ("extend_surface", Controller::extend_option_tokens),
    ("split_surface", Controller::split_option_tokens),
    ("surface_pair", Controller::surface_pair_option_tokens),
    ("surface_tangent", Controller::tangent_option_tokens),
    ("surface_chamfer", Controller::chamfer_option_tokens),
    ("surface_fillet", Controller::fillet_option_tokens),
    (
        "surface_variable_chamfer",
        Controller::variable_chamfer_option_tokens,
    ),
    (
        "surface_variable_blend",
        Controller::variable_blend_option_tokens,
    ),
    (
        "surface_variable_offset",
        Controller::variable_offset_option_tokens,
    ),
    ("surface_shrink", Controller::shrink_option_tokens),
    ("hist_options", Controller::history_options_tokens),
    ("top11", Controller::top11_option_tokens),
    ("settings", Controller::settings_option_tokens),
    ("slash", Controller::slash_option_tokens),
    ("surface_soft_edit", Controller::soft_edit_option_tokens),
    ("solid", Controller::solid_option_tokens),
    ("circle", Controller::circle_option_tokens),
    ("rect", Controller::rect_option_tokens),
    ("interp", Controller::interp_option_tokens),
    ("ellipse", Controller::ellipse_option_tokens),
    ("arc", Controller::arc_option_tokens),
    ("rebuild", Controller::rebuild_option_tokens),
    ("fit", Controller::fit_option_tokens),
    ("refit_srf", Controller::refit_srf_option_tokens),
    ("offset_curve", Controller::offset_curve_option_tokens),
    ("project", Controller::project_option_tokens),
    ("blend", Controller::blend_option_tokens),
    ("isocurve", Controller::isocurve_option_tokens),
    ("pull", Controller::pull_option_tokens),
    ("intersect", Controller::intersect_option_tokens),
    ("crv2view", Controller::crv2view_option_tokens),
    ("through_points", Controller::through_points_option_tokens),
    ("polygon", Controller::polygon_option_tokens),
    ("helix", Controller::helix_option_tokens),
    ("spiral", Controller::spiral_option_tokens),
    ("fillet_corners", Controller::fillet_corners_option_tokens),
    ("divide", Controller::divide_option_tokens),
    ("to_lines", Controller::to_lines_option_tokens),
    ("crv_seam", Controller::crv_seam_option_tokens),
    ("control_curve", Controller::control_curve_option_tokens),
    ("continue_curve", Controller::continue_curve_option_tokens),
    (
        "offset_on_surface",
        Controller::offset_on_surface_option_tokens,
    ),
    ("offset_normal", Controller::offset_normal_option_tokens),
    ("corner", Controller::corner_option_tokens),
    ("cross_section", Controller::cross_section_option_tokens),
    ("curve_soft_edit", Controller::curve_soft_edit_option_tokens),
    ("angle_isocurve", Controller::angle_isocurve_option_tokens),
    ("extrude_surface", Controller::extrude_surface_option_tokens),
    ("heightfield", Controller::heightfield_option_tokens),
    ("extend_curve", Controller::extend_curve_option_tokens),
    ("tween_curves", Controller::tween_curves_option_tokens),
    ("continue_interp", Controller::continue_interp_option_tokens),
    ("arc_blend", Controller::arc_blend_option_tokens),
];

impl CommandOptionInterface for Controller {
    fn command_options(&self) -> Vec<CommandOption> {
        // The interactive InterpCrv owner supplies the live numeric token.
        // Route its draft through the same adapter as native InterpCrv.
        // Actions such as Close and Sharp still require confirmation.
        if let Some(session) = self.addon_session().filter(|s| s.code == lamynus_curves::INTERP)
            && let Some(token) = session.reply.options.iter().find(|o| o.name == "Degree"
                && matches!(o.kind, lamynus_addon_abi::session::OptionKind::Number))
        {
            let mut option = descriptor("interp", "Degree", "Degree=");
            option.id.run = self.command_run;
            option.label = self.tr().token(&token.name, token.value.as_deref());
            option.shortcut = session.curve_shortcut(&token.name);
            option.value = crate::command_options::CommandValue::Integer(
                token.value.as_deref().and_then(|n| n.parse().ok()),
            );
            return vec![option];
        }
        if let Some(edit) = &self.mesh_edit {
            use super::mesh_edit::Mode;
            let tokens: &[&'static str] = match edit.mode {
                Mode::Hole => &[],
                Mode::Vertices | Mode::Naked => &["Vertices", "NakedEdges"],
                Mode::Distance => &["Distance="],
            };
            let mut options: Vec<_> = tokens.iter().map(|&name| {
                let mut option = descriptor("align_mesh", name, name);
                option.id.run = self.command_run;
                option
            }).collect();
            assign_shortcuts(&mut options);
            return options;
        }
        if let Some(direction) = &self.curve_direction {
            return direction.option().map_or_else(Vec::new, |token| {
                let mut options = vec![descriptor("curve_direction", token, token)];
                options[0].id.run = self.command_run;
                assign_shortcuts(&mut options);
                options
            });
        }
        if let Some(session) = &self.view_capture {
            if session.stage == crate::viewport_capture::Stage::Path {
                let mut options = vec![descriptor("view_capture", "Browse", "Browse")];
                options[0].id.run = self.command_run;
                assign_shortcuts(&mut options);
                return options;
            }
            if session.stage != crate::viewport_capture::Stage::Settings {
                return Vec::new();
            }
            let settings = &session.settings;
            let mut options = Vec::new();
            for (label, value, cmd) in [
                (
                    "Width",
                    settings
                        .width
                        .map_or_else(|| "Viewport".into(), |v| v.to_string()),
                    "Width=",
                ),
                (
                    "Height",
                    settings
                        .height
                        .map_or_else(|| "Viewport".into(), |v| v.to_string()),
                    "Height=",
                ),
                ("Scale", settings.scale.to_string(), "Scale="),
            ] {
                let mut option = descriptor("view_capture", label, cmd);
                option.label = format!("{label}={value}");
                option.id.run = self.command_run;
                options.push(option);
            }
            for (name, current, on, off) in [
                ("DrawGrid", settings.grid, "DrawGrid=Yes", "DrawGrid=No"),
                (
                    "DrawWorldAxes",
                    settings.world_axes,
                    "DrawWorldAxes=Yes",
                    "DrawWorldAxes=No",
                ),
                (
                    "DrawCPlaneAxes",
                    settings.cplane_axes,
                    "DrawCPlaneAxes=Yes",
                    "DrawCPlaneAxes=No",
                ),
                (
                    "TransparentBackground",
                    settings.transparent,
                    "TransparentBackground=Yes",
                    "TransparentBackground=No",
                ),
            ] {
                let mut option = descriptor("view_capture", name, if current { off } else { on });
                option.label = if current { on } else { off }.into();
                option.id.run = self.command_run;
                options.push(option);
            }
            assign_shortcuts(&mut options);
            return options;
        }
        if self.ring_rail_history_pending() { return Vec::new(); }
        if self.ring_rail_confirmation_pending() {
            let mut options = vec![descriptor("ring_rail_replace", "Yes", "Yes"), descriptor("ring_rail_replace", "No", "No"), descriptor("ring_rail_replace", "Cancel", "Cancel")];
            for option in &mut options { option.id.run = self.command_run; }
            assign_shortcuts(&mut options);
            return options;
        }
        if self.ring_rail_is_open() { return self.ring_rail_options(); }
        if self.polyline_pending.is_some() {
            return self
                .polyline_command_options()
                .into_iter()
                .map(|option| CommandOption {
                    id: CommandOptionId {
                        owner: "polyline",
                        name: option.id.name(),
                        run: self.command_run,
                    },
                    kind: match option.id.kind() {
                        PolylineOptionKind::Toggle => Kind::Toggle,
                        PolylineOptionKind::Choice => Kind::Choice,
                        PolylineOptionKind::Number => Kind::Number,
                        PolylineOptionKind::Point => Kind::Point,
                        PolylineOptionKind::Action => Kind::Action,
                    },
                    label: option.label(),
                    value: match option.value {
                        crate::polyline_options::PolylineOptionValue::Flag(value) => {
                            crate::command_options::CommandValue::Flag(value)
                        }
                        crate::polyline_options::PolylineOptionValue::Choice(value) => {
                            crate::command_options::CommandValue::Choice(value)
                        }
                        crate::polyline_options::PolylineOptionValue::Number(value) => {
                            crate::command_options::CommandValue::Number(value)
                        }
                        crate::polyline_options::PolylineOptionValue::Point(value) => {
                            crate::command_options::CommandValue::Point(value)
                        }
                        crate::polyline_options::PolylineOptionValue::None => {
                            crate::command_options::CommandValue::None
                        }
                    },
                    shortcut: Some(option.id.shortcut()),
                    activation: Activation::Polyline(option.id),
                })
                .collect();
        }
        if let Some(session) = &self.session
            && session.feature == super::LINE
        {
            // Matrix Line: BothSides is the only command-line option. A length is
            // typed as a bare number at the end prompt, not offered as an option.
            if session.start.is_some() {
                return Vec::new();
            }
            let mut options = vec![descriptor(
                "line",
                "BothSides",
                if session.both_sides {
                    "BothSides=No"
                } else {
                    "BothSides=Yes"
                },
            )];
            options[0].kind = Kind::Toggle;
            options[0].label = format!("BothSides={}", yes_no(session.both_sides));
            options[0].value = crate::command_options::CommandValue::Flag(session.both_sides);
            assign_shortcuts(&mut options);
            for option in &mut options {
                option.id.run = self.command_run;
            }
            return options;
        }
        if self.gem_cutters.is_some() {
            return self.gem_cutter_command_options();
        }
        if self.row_cutters.is_some() {
            return self.row_cutter_command_options();
        }
        if self.ring_cutters.is_some() {
            return self.ring_cutter_command_options();
        }
        if self.bezel_cutter_active() {
            return self.bezel_cutter_command_options();
        }
        if self.head_pending.is_some() {
            return self.head_command_options();
        }
        if self.gem_session.is_some() {
            return self.gem_session_command_options();
        }
        if self.gem_placement.is_some() {
            return self.gem_placement_command_options();
        }
        if self.gem_cluster.is_some() {
            return self.gem_cluster_command_options();
        }
        if self.gem_pave.is_some() {
            return self.gem_pave_command_options();
        }
        if self.gem_edits.is_some() {
            return self.gem_edits_command_options();
        }
        for &(owner, provider) in PROVIDERS {
            let tokens = provider(self);
            if tokens.is_empty() {
                continue;
            }
            let mut options: Vec<_> = tokens
                .into_iter()
                .map(|(label, command)| {
                    let mut option = descriptor(owner, label, command);
                    self.describe_command_option(owner, &mut option);
                    option.value = self.typed_value(owner, option.id.name);
                    option
                })
                .collect();
            assign_shortcuts(&mut options);
            for option in &mut options {
                option.id.run = self.command_run;
            }
            return options;
        }
        Vec::new()
    }

    fn activate_command_option(&mut self, id: CommandOptionId) -> Result<CommandOptionEffect> {
        let option = self
            .command_options()
            .into_iter()
            .find(|option| option.id == id)
            .ok_or(Error::Invalid(
                "command option unavailable in this input stage",
            ))?;
        match option.activation {
            Activation::Draft(prefix) => Ok(CommandOptionEffect::Draft(prefix.into())),
            Activation::Submit(command) => {
                self.submit(command)?;
                Ok(CommandOptionEffect::Applied)
            }
            Activation::Polyline(id) => {
                self.input_revision = self.input_revision.wrapping_add(1);
                self.activate_polyline_option(id)?;
                Ok(CommandOptionEffect::Applied)
            }
        }
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "Yes" } else { "No" }
}
fn numeric_label(name: &str, value: Option<f64>) -> String {
    value.map_or_else(|| format!("{name}="), |value| format!("{name}={value}"))
}
fn descriptor(owner: &'static str, label: &'static str, command: &'static str) -> CommandOption {
    let entry = command.ends_with('=');
    let name = if entry {
        label.trim_end_matches('=')
    } else {
        label
    };
    CommandOption {
        id: CommandOptionId {
            owner,
            name,
            run: 0,
        },
        kind: if entry {
            match name {
                "File" => Kind::Text,
                "Axis" | "Point" | "Direction" => Kind::Point,
                _ => Kind::Number,
            }
        } else if command.contains('=') {
            Kind::Choice
        } else {
            Kind::Action
        },
        label: label.into(),
        value: crate::command_options::CommandValue::None,
        shortcut: None,
        activation: if entry {
            Activation::Draft(command)
        } else {
            Activation::Submit(command)
        },
    }
}

impl Controller {
    fn ring_rail_options(&self) -> Vec<CommandOption> {
        use crate::command_options::CommandValue;
        let direct = self.builder.as_ref().filter(|builder| builder.kind() == lamynus_core::builder::BuilderKind::RingRail);
        let addon = self.addon_builder.as_ref();
        let text = |field: &str, key: &str| -> Option<String> {
            if let Some(builder) = direct {
                builder.field(field).map(|field| match &field.value {
                    lamynus_core::request::Value::Choice(value) => value.clone(),
                    lamynus_core::request::Value::Quantity { value, .. } | lamynus_core::request::Value::Number(value) => value.to_string(),
                    _ => String::new(),
                })
            } else { addon.and_then(|builder| builder.value(key)).map(|value| match value {
                lamynus_addons::settings::SettingValue::Str(value) => value.clone(),
                lamynus_addons::settings::SettingValue::Float(value) => value.to_string(),
                lamynus_addons::settings::SettingValue::Int(value) => value.to_string(),
                lamynus_addons::settings::SettingValue::Bool(value) => value.to_string(),
            }) }
        };
        let mut options = Vec::new();
        for (name, prefix, field, key) in [
            ("SizeSystem", "SizeSystem=", "standard", "rr_size_system"),
            ("RingSize", "RingSize=", "us_size", "rr_ring_size"),
            ("CenterX", "CenterX=", "center_x_mm", "rr_center_x"),
            ("CenterY", "CenterY=", "center_y_mm", "rr_center_y"),
            ("CenterZ", "CenterZ=", "center_z_mm", "rr_center_z"),
        ] {
            let value = match (name, self.ring_rail_size()) {
                ("SizeSystem", Some((system, _))) => system.to_owned(),
                ("RingSize", Some((_, size))) => size.to_string(),
                _ => text(field, key).unwrap_or_default(),
            };
            let mut option = descriptor("ring_rail", name, prefix);
            option.kind = if name == "SizeSystem" { Kind::Text } else { Kind::Number };
            option.value = if name == "SizeSystem" { CommandValue::Text(Some(value.clone())) }
                else { CommandValue::Number(value.parse().ok()) };
            option.label = format!("{name}={value}");
            options.push(option);
        }
        if let Some(builder) = direct {
            let mut option = descriptor("ring_rail", "Diameter", "Diameter=");
            let value = builder.field("diameter_mm").and_then(lamynus_core::builder::BuilderField::numeric);
            option.value = CommandValue::Number(value);
            option.label = numeric_label("Diameter", value);
            options.push(option);
        }
        let name = self.ring_rail_selected_shape().map(|shape| shape.name()).unwrap_or("Round").to_owned();
        let mut shape = descriptor("ring_rail", "Shape", "Shape=");
        shape.kind = Kind::Text; shape.label = format!("Shape={name}"); shape.value = CommandValue::Text(Some(name));
        options.push(shape);
        if self.selected_ordered().as_slice().first().is_some_and(|id| self.selected_ordered().len() == 1
            && self.document().entities.get(id).is_some_and(|entity| matches!(entity.geometry, lamynus_core::geometry::Geometry::Curve(_)))) {
            let mut save = descriptor("ring_rail", "ShapeSave", "ShapeSave="); save.kind = Kind::Text; options.push(save);
        }
        assign_shortcuts(&mut options);
        for option in &mut options { option.id.run = self.command_run; }
        options
    }

    /// Normalize only declared assignment names/fixed choices. Values and owner
    /// validation are preserved; arbitrary geometry input is never rewritten.
    pub(super) fn canonical_option_assignment(&self, text: &str) -> Option<String> {
        let text = text.trim();
        let (name, value) = text.split_once('=')?;
        for option in self.command_options() {
            match option.activation {
                Activation::Draft(prefix)
                    if prefix.trim_end_matches('=').eq_ignore_ascii_case(name) =>
                {
                    return Some(format!("{prefix}{value}"));
                }
                Activation::Submit(command) if command.eq_ignore_ascii_case(text) => {
                    return Some(command.into());
                }
                _ => {}
            }
        }
        None
    }

    /// Typed current values for owners that already expose their state directly.
    /// Other providers keep `None` until their bridge is replaced.
    fn typed_value(&self, owner: &str, name: &str) -> crate::command_options::CommandValue {
        use crate::command_options::CommandValue;
        match owner {
            "solid" if name == "MarkFoci" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-013")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.ellipsoid_mark_foci)),
            "solid" if name == "Diameter" => self.solid_pending.as_ref()
                .map_or(CommandValue::None, |p| match p.feature {
                    "LAMYNUS-SOLID-011" => CommandValue::Flag(p.pipe_diameter),
                    "LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-016" | "LAMYNUS-SOLID-019" | "LAMYNUS-SOLID-017" => CommandValue::Flag(p.cone_diameter),
                    _ => CommandValue::None,
                }),
            "solid" if name == "Area" => self.solid_pending.as_ref()
                .filter(|p|matches!(p.feature,"LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-017" | "LAMYNUS-SOLID-019"))
                .map_or(CommandValue::None,|p|CommandValue::Flag(p.cone_area)),
            "solid" if name == "Solid" => self.solid_pending.as_ref()
                .filter(|p|matches!(p.feature,"LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-016" | "LAMYNUS-SOLID-019" | "LAMYNUS-SOLID-018"))
                .map_or(CommandValue::None,|p|CommandValue::Flag(p.cone_flags.solid())),
            "solid" if name == "BothSides" => self.solid_pending.as_ref()
                .filter(|p|p.feature=="LAMYNUS-SOLID-017")
                .map_or(CommandValue::None,|p|CommandValue::Flag(p.cone_flags.both_sides())),
            "solid" if name == "Thick" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-011")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.pipe_thick)),
            "solid" if name == "Cap" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-011")
                .map_or(CommandValue::None, |p| CommandValue::Choice(if p.pipe_round { "Round" } else if p.pipe_capped { "Flat" } else { "None" })),
            "solid" if name == "ShapeBlending=Global" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-011")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.pipe_global)),
            "solid" if name == "DeleteInput" => self.solid_pending.as_ref()
                .filter(|p| matches!(p.feature, "LAMYNUS-SOLID-001" | "LAMYNUS-SOLID-002" | "LAMYNUS-SOLID-003" | "LAMYNUS-SOLID-004" | "SolidBooleanSplit" | "SolidCreateSolid"))
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.difference_delete_input)),
            "solid" if name == "Copy" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-006")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.extract_copy)),
            "solid" if name == "NextRadius" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-007")
                .map_or(CommandValue::None, |p| CommandValue::Number(p.fillet_radius.map(|v| v / self.document().page_unit.factor()))),
            "solid" if name == "CurrentRadius" => CommandValue::Number(self.solid_fillet_current_radius().map(|v| v / self.document().page_unit.factor())),
            "solid" if name == "Thickness" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-029")
                .map_or(CommandValue::None, |p| CommandValue::Number(p.shell_thickness)),
            "solid" if name == "ShowRadius" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-007")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.fillet_show_radius)),
            "solid" if name == "LinkHandles" => self.solid_pending.as_ref()
                .filter(|p| p.feature == "LAMYNUS-SOLID-007")
                .map_or(CommandValue::None, |p| CommandValue::Flag(p.fillet_link_handles)),
            "annotation" => {
                let Some(p) = &self.annotation_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Height" => CommandValue::Number(Some(p.record.style.height_mm)),
                    "Arrow" => CommandValue::Number(Some(p.record.style.arrow_mm)),
                    "Precision" => CommandValue::Integer(Some(p.record.style.precision)),
                    "Scale" => CommandValue::Number(Some(p.record.style.scale)),
                    "Angle" => CommandValue::Number(Some(p.record.rotation_degrees)),
                    "Text" => CommandValue::Text(p.record.text.clone()),
                    "Position" => CommandValue::Point(Some(p.record.text_point)),
                    _ => CommandValue::None,
                }
            }
            "measure" => {
                let Some(p) = &self.measure_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Continuous" => CommandValue::Flag(p.options.continuous),
                    "Ortho" => CommandValue::Flag(p.options.ortho),
                    "U" | "V" => CommandValue::Number(
                        p.options
                            .iso
                            .filter(|(u, _)| *u == (name == "U"))
                            .map(|(_, v)| v),
                    ),
                    _ => CommandValue::None,
                }
            }
            "transform" => {
                let Some(p) = &self.transform_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Spacing" => CommandValue::Number(p.options.spacing),
                    "Count" => CommandValue::Integer(p.numbers.first().map(|n| *n as usize)),
                    "Basepoint" => CommandValue::Point(p.options.basepoint),
                    "Preview" => CommandValue::Flag(p.options.preview),
                    "SetX" => CommandValue::Flag(p.options.axes[0]),
                    "SetY" => CommandValue::Flag(p.options.axes[1]),
                    "SetZ" => CommandValue::Flag(p.options.axes[2]),
                    "World" | "CPlane" => CommandValue::Choice(if p.options.align_cplane {
                        "CPlane"
                    } else {
                        "World"
                    }),
                    "NoRotation" | "Freeform" | "Roadlike" => {
                        CommandValue::Choice(p.options.orientation.name())
                    }
                    "Indices" => CommandValue::Text(Some(
                        p.options
                            .indices
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    )),
                    _ => CommandValue::None,
                }
            }
            "helix" => {
                let Some(pending) = &self.helix_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Radius" => CommandValue::Number(pending.radius),
                    "Height" => CommandValue::Number(Some(pending.height)),
                    "Turns" => CommandValue::Number(Some(pending.turns)),
                    "Axis" => CommandValue::Point(pending.axis),
                    _ => CommandValue::None,
                }
            }
            "spiral" => {
                let Some(pending) = &self.spiral_pending else {
                    return CommandValue::None;
                };
                match name {
                    "StartRadius" => CommandValue::Number(pending.start_radius),
                    "EndRadius" => CommandValue::Number(pending.end_radius),
                    "Turns" => CommandValue::Number(Some(pending.turns)),
                    "Height" => CommandValue::Number(Some(pending.height)),
                    "Axis" => CommandValue::Point(pending.axis),
                    _ => CommandValue::None,
                }
            }
            "angle_isocurve" => {
                let Some(pending) = &self.angle_isocurve_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Angle" => CommandValue::Number(Some(pending.angle)),
                    "Direction" => CommandValue::Choice(if pending.axis == 0 { "U" } else { "V" }),
                    _ => CommandValue::None,
                }
            }
            "offset_curve" => {
                let Some(pending) = &self.offset_curve_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Distance" => CommandValue::Number(Some(pending.distance)),
                    _ => CommandValue::None,
                }
            }
            "fit" => {
                let Some(pending) = &self.fit_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Tolerance" => CommandValue::Number(Some(pending.tolerance)),
                    _ => CommandValue::None,
                }
            }
            "refit_srf" => {
                let Some(pending) = &self.refit_srf_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Tolerance" => CommandValue::Number(Some(pending.tolerance)),
                    _ => CommandValue::None,
                }
            }
            "cross_section" => {
                let Some(pending) = &self.cross_section_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Count" => CommandValue::Integer(Some(pending.count)),
                    "Spacing" => CommandValue::Number(Some(pending.spacing)),
                    _ => CommandValue::None,
                }
            }
            "extrude_surface" => {
                let Some(pending) = &self.extrude_surface_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Height" => CommandValue::Number(Some(pending.height)),
                    _ => CommandValue::None,
                }
            }
            "divide" => {
                let Some(pending) = &self.divide_pending else {
                    return CommandValue::None;
                };
                match name {
                    "Count" => CommandValue::Integer(Some(pending.count)),
                    _ => CommandValue::None,
                }
            }
            "rebuild" => match &self.rebuild_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                Some(pending) if name == "Points" => CommandValue::Integer(Some(pending.points)),
                _ => CommandValue::None,
            },
            "project" => match &self.project_pending {
                Some(pending) if name == "Direction" => CommandValue::Point(pending.direction),
                _ => CommandValue::None,
            },
            "blend" => match &self.blend_pending {
                Some(pending) if name == "Scale1" => CommandValue::Number(Some(pending.scale1)),
                Some(pending) if name == "Scale2" => CommandValue::Number(Some(pending.scale2)),
                _ => CommandValue::None,
            },
            "pull" => match &self.pull_pending {
                Some(pending) if name == "Tolerance" => {
                    CommandValue::Number(Some(pending.tolerance))
                }
                _ => CommandValue::None,
            },
            "intersect" => match &self.intersect_pending {
                Some(pending) if name == "Tolerance" => {
                    CommandValue::Number(Some(pending.tolerance))
                }
                _ => CommandValue::None,
            },
            "polygon" => match &self.polygon_pending {
                Some(pending) if name == "Sides" => CommandValue::Integer(Some(pending.sides)),
                Some(pending) if name == "Radius" => CommandValue::Number(pending.radius),
                Some(pending) if name == "Circumscribed" => {
                    CommandValue::Flag(pending.circumscribed)
                }
                _ => CommandValue::None,
            },
            "through_points" => match &self.through_points_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                Some(pending) if name == "Closed" => CommandValue::Flag(pending.closed),
                _ => CommandValue::None,
            },
            "crv_seam" => match &self.crv_seam_pending {
                Some(pending) if name == "Seam" => CommandValue::Number(Some(pending.fraction)),
                _ => CommandValue::None,
            },
            "extend_curve" => match &self.extend_curve_pending {
                Some(pending) if name == "Length" => CommandValue::Number(Some(pending.length)),
                Some(pending) if name == "End" => CommandValue::Flag(!pending.at_start),
                Some(pending) if name == "Start" => CommandValue::Flag(pending.at_start),
                _ => CommandValue::None,
            },
            "tween_curves" => match &self.tween_curves_pending {
                Some(pending) if name == "Count" => CommandValue::Integer(Some(pending.count)),
                _ => CommandValue::None,
            },
            "fillet_corners" => match &self.fillet_corners_pending {
                Some(pending) if name == "Radius" => CommandValue::Number(Some(pending.radius)),
                _ => CommandValue::None,
            },
            "to_lines" => match &self.to_lines_pending {
                Some(pending) if name == "Count" => CommandValue::Integer(Some(pending.count)),
                _ => CommandValue::None,
            },
            "offset_on_surface" => match &self.offset_on_surface_pending {
                Some(pending) if name == "Distance" => CommandValue::Number(Some(pending.distance)),
                _ => CommandValue::None,
            },
            "offset_normal" => match &self.offset_normal_pending {
                Some(pending) if name == "Distance" => CommandValue::Number(Some(pending.distance)),
                _ => CommandValue::None,
            },
            "arc" => match &self.arc_pending {
                Some(pending) if name == "Radius" => CommandValue::Number(pending.radius),
                Some(pending) if name == "3Point" => {
                    CommandValue::Flag(pending.mode == "ThreePoint")
                }
                Some(pending) if name == "Center" => CommandValue::Flag(pending.mode == "Center"),
                Some(pending) if name == "StartPoint" => {
                    CommandValue::Flag(pending.mode == "StartPoint")
                }
                _ => CommandValue::None,
            },
            "rect" => match &self.rect_pending {
                Some(pending) if name == "Length" => CommandValue::Number(pending.width),
                Some(pending) if name == "Width" => CommandValue::Number(pending.width),
                Some(pending) if name == "Height" => CommandValue::Number(pending.height),
                Some(pending) if name == "Square" => CommandValue::Flag(pending.square),
                Some(pending) if name == "Center" => CommandValue::Flag(pending.mode == "Center"),
                Some(pending) if name == "3Point" => {
                    CommandValue::Flag(pending.mode == "ThreePoint")
                }
                Some(pending) if name == "Vertical" => {
                    CommandValue::Flag(pending.mode == "Vertical")
                }
                _ => CommandValue::None,
            },
            "circle" => match &self.circle_pending {
                Some(pending)
                    if matches!(name, "Radius" | "Diameter" | "Circumference" | "Area") =>
                {
                    CommandValue::Flag(pending.size == name)
                }
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                Some(pending) if name == "PointCount" => {
                    CommandValue::Integer(Some(pending.point_count))
                }
                Some(pending) if name == "Deformable" => CommandValue::Flag(pending.deformable),
                Some(pending) if name == "Solution=1" => CommandValue::Flag(pending.solution == 1),
                Some(pending) if name == "Solution=2" => CommandValue::Flag(pending.solution == 2),
                _ => CommandValue::None,
            },
            "ellipse" => match &self.ellipse_pending {
                Some(pending) if name == "RadiusX" => CommandValue::Number(pending.radius_x),
                Some(pending) if name == "RadiusY" => CommandValue::Number(pending.radius_y),
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                Some(pending) if name == "PointCount" => {
                    CommandValue::Integer(Some(pending.point_count))
                }
                Some(pending) if name == "Deformable" => CommandValue::Flag(pending.deformable),
                Some(pending) if name == "MarkFoci" => CommandValue::Flag(pending.mark_foci),
                Some(pending) if name == "Center" => CommandValue::Flag(pending.mode == "Center"),
                Some(pending) if name == "Corner" => CommandValue::Flag(pending.mode == "Corner"),
                Some(pending) if name == "Vertical" => {
                    CommandValue::Flag(pending.mode == "Vertical")
                }
                Some(pending) if name == "Diameter" => {
                    CommandValue::Flag(pending.mode == "Diameter")
                }
                Some(pending) if name == "FromFoci" => {
                    CommandValue::Flag(pending.mode == "FromFoci")
                }
                Some(pending) if name == "AroundCurve" => {
                    CommandValue::Flag(pending.mode == "AroundCurve")
                }
                _ => CommandValue::None,
            },
            "interp" => match &self.interp_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                Some(pending) if name == "Close" => CommandValue::Flag(pending.close),
                _ => CommandValue::None,
            },
            "control_curve" => match &self.control_curve_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                _ => CommandValue::None,
            },
            "continue_curve" => match &self.continue_curve_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                _ => CommandValue::None,
            },
            "continue_interp" => match &self.continue_interp_pending {
                Some(pending) if name == "Degree" => CommandValue::Integer(Some(pending.degree)),
                _ => CommandValue::None,
            },
            "heightfield" => match &self.heightfield_pending {
                Some(pending) if name == "Height" => CommandValue::Number(Some(pending.height)),
                Some(pending) if name == "Size" => CommandValue::Number(Some(pending.size)),
                Some(pending) if name == "File" => CommandValue::Text(pending.file.clone()),
                _ => CommandValue::None,
            },
            "corner" => match &self.corner_pending {
                Some(pending) if name == "Radius" => CommandValue::Number(Some(pending.radius)),
                Some(pending) if name == "Distance" => CommandValue::Number(Some(pending.distance)),
                _ => CommandValue::None,
            },
            "hist_options" => match &self.history_options_pending {
                Some(pending) if name == "Closed" => CommandValue::Flag(pending.closed),
                Some(pending) if name == "Flip" => CommandValue::Flag(pending.flip),
                _ => CommandValue::None,
            },
            "isocurve" => match &self.isocurve_pending {
                Some(pending) if name == "U" => {
                    if pending.iso == lamynus_core::surface_kernel::SurfaceIso::U {
                        CommandValue::Number(Some(pending.value))
                    } else {
                        CommandValue::None
                    }
                }
                Some(pending) if name == "V" => {
                    if pending.iso == lamynus_core::surface_kernel::SurfaceIso::V {
                        CommandValue::Number(Some(pending.value))
                    } else {
                        CommandValue::None
                    }
                }
                _ => CommandValue::None,
            },
            "surface_tangent" => match &self.tangent_pending {
                Some(pending) if name == "Direction" => CommandValue::Point(pending.direction),
                _ => CommandValue::None,
            },
            "surface_pair" => match &self.surface_pair_pending {
                Some(pending) if name == "Source" => {
                    CommandValue::Choice(match pending.source_edge {
                        Some(lamynus_core::surface_ops::SurfaceEdge::U0) => "U0",
                        Some(lamynus_core::surface_ops::SurfaceEdge::U1) => "U1",
                        Some(lamynus_core::surface_ops::SurfaceEdge::V0) => "V0",
                        Some(lamynus_core::surface_ops::SurfaceEdge::V1) => "V1",
                        None => return CommandValue::None,
                    })
                }
                Some(pending) if name == "Target" => {
                    CommandValue::Choice(match pending.target_edge {
                        Some(lamynus_core::surface_ops::SurfaceEdge::U0) => "U0",
                        Some(lamynus_core::surface_ops::SurfaceEdge::U1) => "U1",
                        Some(lamynus_core::surface_ops::SurfaceEdge::V0) => "V0",
                        Some(lamynus_core::surface_ops::SurfaceEdge::V1) => "V1",
                        None => return CommandValue::None,
                    })
                }
                Some(pending) if name == "Continuity=" => {
                    CommandValue::Choice(super::surface_edit::continuity_label(pending.continuity))
                }
                _ => CommandValue::None,
            },
            "slash" => match &self.slash_pending {
                Some(pending) if name == "First" => {
                    CommandValue::Point(pending.points.first().copied())
                }
                Some(pending) if name == "Second" => {
                    CommandValue::Point(pending.points.get(1).copied())
                }
                _ => CommandValue::None,
            },
            "top11" if name == "ExtendLines" => CommandValue::Flag(self.trim_extend_lines),
            "top11" if name == "ApparentIntersections" => CommandValue::Flag(self.trim_apparent_view.is_some()),
            "top11" => match &self.top11_pending {
                Some(super::top11::Top11Pending::SplitMany { shrink: Some(value), .. }) if name == "Shrink" => CommandValue::Flag(*value),
                Some(super::top11::Top11Pending::SplitIso { shrink, .. }) if name == "Shrink" => CommandValue::Flag(*shrink),
                Some(super::top11::Top11Pending::SplitIso { direction, .. }) if name == "Direction" => {
                    CommandValue::Choice(match direction {
                        super::top11::SplitIsoDirection::U => "U",
                        super::top11::SplitIsoDirection::V => "V",
                        super::top11::SplitIsoDirection::Both => "Both",
                    })
                }
                Some(super::top11::Top11Pending::Move { vertical, .. }) if name == "Vertical" => {
                    CommandValue::Flag(*vertical)
                }
                Some(super::top11::Top11Pending::Duplicate {
                    vertical,
                    from_last,
                    use_last_distance,
                    use_last_direction,
                    ..
                }) => match name {
                    "Vertical" => CommandValue::Flag(*vertical),
                    "FromLastPoint" => CommandValue::Flag(*from_last),
                    "UseLastDistance" => CommandValue::Flag(*use_last_distance),
                    "UseLastDirection" => CommandValue::Flag(*use_last_direction),
                    _ => CommandValue::None,
                },
                Some(super::top11::Top11Pending::Mirror { history, .. }) if name == "History" => {
                    CommandValue::Flag(*history)
                }
                Some(super::top11::Top11Pending::Mirror { copy, .. }) if name == "Copy" => {
                    CommandValue::Flag(*copy)
                }
                Some(super::top11::Top11Pending::Rotate { copy, .. }) if name == "Copy" => {
                    CommandValue::Flag(*copy)
                }
                _ => CommandValue::None,
            },
            "seam" => match &self.seam_pending {
                Some(pending) if name == "Axis" => CommandValue::Choice(match pending.axis {
                    Some(lamynus_core::surface_ops::SurfaceIso::U) => "U",
                    Some(lamynus_core::surface_ops::SurfaceIso::V) => "V",
                    None => return CommandValue::None,
                }),
                Some(pending) if name == "Tolerance" => CommandValue::Number(pending.tolerance_mm),
                _ => CommandValue::None,
            },
            "split_surface" => match &self.split_pending {
                Some(pending) if name == "Parameter" => CommandValue::Number(pending.parameter),
                _ => CommandValue::None,
            },
            "surface_fillet" => match &self.fillet_pending {
                Some(pending) if name == "Radius" => CommandValue::Number(pending.start_radius),
                Some(pending) if name == "Start" => CommandValue::Number(pending.start_radius),
                Some(pending) if name == "End" => CommandValue::Number(pending.end_radius),
                _ => CommandValue::None,
            },
            "surface_variable_chamfer" => match &self.variable_chamfer_pending {
                Some(pending) if name == "Start" => CommandValue::Number(pending.start_setback),
                Some(pending) if name == "End" => CommandValue::Number(pending.end_setback),
                _ => CommandValue::None,
            },
            "surface_variable_blend" => match &self.variable_blend_pending {
                Some(pending) if name == "Start" => CommandValue::Number(pending.start_scale),
                Some(pending) if name == "End" => CommandValue::Number(pending.end_scale),
                _ => CommandValue::None,
            },
            "surface_variable_offset" => match &self.variable_offset_pending {
                Some(pending) if name == "Start" => CommandValue::Number(pending.start),
                Some(pending) if name == "End" => CommandValue::Number(pending.end),
                _ => CommandValue::None,
            },
            "surface_shrink" => match &self.shrink_pending {
                Some(pending) if name == "U0" => CommandValue::Number(pending.u0),
                Some(pending) if name == "U1" => CommandValue::Number(pending.u1),
                Some(pending) if name == "V0" => CommandValue::Number(pending.v0),
                Some(pending) if name == "V1" => CommandValue::Number(pending.v1),
                _ => CommandValue::None,
            },
            "surface_soft_edit" => {
                let Some(pending) = &self.soft_edit_pending else {
                    return CommandValue::None;
                };
                match name {
                    "U" => CommandValue::Number(pending.base[0]),
                    "V" => CommandValue::Number(pending.base[1]),
                    "Dx" => CommandValue::Number(pending.delta[0]),
                    "Dy" => CommandValue::Number(pending.delta[1]),
                    "Dz" => CommandValue::Number(pending.delta[2]),
                    "UDistance" => CommandValue::Number(Some(pending.u_distance)),
                    "VDistance" => CommandValue::Number(Some(pending.v_distance)),
                    "Copy" => CommandValue::Flag(pending.copy),
                    "FixEdges" => CommandValue::Flag(pending.fix_edges),
                    _ => CommandValue::None,
                }
            }
            _ => CommandValue::None,
        }
    }
    fn describe_command_option(&self, owner: &str, option: &mut CommandOption) {
        let name = option.id.name;
        macro_rules! numbers {
            ($pending:ident, $($key:literal => $field:ident),+ $(,)?) => {
                if let Some(p) = &self.$pending {
                    match name { $($key => option.label = format!("{name}={}", p.$field),)+ _ => {} }
                }
            };
        }
        macro_rules! optional_numbers {
            ($pending:ident, $($key:literal => $field:ident),+ $(,)?) => {
                if let Some(p) = &self.$pending {
                    match name { $($key => option.label = numeric_label(name, p.$field),)+ _ => {} }
                }
            };
        }
        macro_rules! flag {
            ($value:expr) => {{
                option.kind = Kind::Toggle;
                option.label = format!("{name}={}", yes_no($value));
            }};
        }
        macro_rules! mode {
            ($value:expr) => {{
                let target = match name {
                    "2Point" => "TwoPoint",
                    "3Point" => "ThreePoint",
                    "4Point" => "FourPoint",
                    _ => name,
                };
                option.kind = Kind::Choice;
                option.label = format!("{name}={}", yes_no($value == target));
            }};
        }
        match owner {
            "top11" if name == "ExtendLines" => { flag!(self.trim_extend_lines); }
            "top11" if name == "ApparentIntersections" => { flag!(self.trim_apparent_view.is_some()); }
            "top11" if name == "Shrink" => {
                if let Some(super::top11::Top11Pending::SplitIso { shrink, .. }) = &self.top11_pending {
                    flag!(*shrink);
                } else if let Some(super::top11::Top11Pending::SplitMany { shrink: Some(value), .. }) = &self.top11_pending {
                    flag!(*value);
                }
            }
            "top11" if name == "Direction" => {
                if let Some(super::top11::Top11Pending::SplitIso { direction, .. }) = &self.top11_pending {
                    option.kind = Kind::Choice;
                    option.label = format!("Direction={}", match direction {
                        super::top11::SplitIsoDirection::U => "U",
                        super::top11::SplitIsoDirection::V => "V",
                        super::top11::SplitIsoDirection::Both => "Both",
                    });
                }
            }
            "annotation" => {
                if let Some(p) = &self.annotation_pending {
                    match name {
                        "Text" => option.kind = Kind::Text,
                        "Position" | "Point1" | "Point2" | "Point3" => option.kind = Kind::Point,
                        "Height" => {
                            option.label = numeric_label(name, Some(p.record.style.height_mm))
                        }
                        "Arrow" => {
                            option.label = numeric_label(name, Some(p.record.style.arrow_mm))
                        }
                        "Scale" => option.label = numeric_label(name, Some(p.record.style.scale)),
                        "Precision" => {
                            option.label = format!("Precision={}", p.record.style.precision)
                        }
                        "Angle" => {
                            option.label = numeric_label(name, Some(p.record.rotation_degrees))
                        }
                        _ => {}
                    }
                }
            }
            "measure" => {
                if let Some(p) = &self.measure_pending {
                    match name {
                        "Continuous" => flag!(p.options.continuous),
                        "Ortho" => flag!(p.options.ortho),
                        _ => {}
                    }
                }
            }
            "transform" => {
                if let Some(p) = &self.transform_pending {
                    match name {
                        "Preview" => flag!(p.options.preview),
                        "SetX" => flag!(p.options.axes[0]),
                        "SetY" => flag!(p.options.axes[1]),
                        "SetZ" => flag!(p.options.axes[2]),
                        "NoRotation" | "Freeform" | "Roadlike" => {
                            mode!(p.options.orientation.name())
                        }
                        "World" | "CPlane" => mode!(if p.options.align_cplane {
                            "CPlane"
                        } else {
                            "World"
                        }),
                        "Indices" => {
                            option.kind = Kind::Text;
                        }
                        "Spacing" => option.label = numeric_label(name, p.options.spacing),
                        _ => {}
                    }
                }
            }
            "angle_isocurve" => {
                numbers!(angle_isocurve_pending, "Angle" => angle);
                if name == "Direction" {
                    option.kind = Kind::Choice;
                    option.label = format!(
                        "Direction={}",
                        if self.angle_isocurve_pending.as_ref().unwrap().axis == 0 {
                            "U"
                        } else {
                            "V"
                        }
                    );
                }
            }
            "arc" => {
                optional_numbers!(arc_pending, "Radius" => radius);
                if let Some(p) = &self.arc_pending {
                    // Mode words stay plain and the current mode is the prompt word
                    // (Rhino p22: `Center of circle ( Deformable Vertical ... )`).
                    if name == "Diameter" {
                        option.label = numeric_label(name, p.radius.map(|r| r * 2.));
                    }
                }
            }
            "blend" => {
                numbers!(blend_pending, "Scale1" => scale1, "Scale2" => scale2);
            }
            "circle" => {
                numbers!(circle_pending, "Degree" => degree, "PointCount" => point_count, "Solution" => solution);
                if let Some(p) = &self.circle_pending {
                    // The prompt carries the current mode and measure; the options stay
                    // plain words, exactly like the Matrix `Center of circle (...)` line.
                    match name {
                        "Point" => {
                            if let Some([x, y, z]) = p.tangent_point {
                                option.label = format!("Point={x},{y},{z}");
                            }
                        }
                        _ => {}
                    }
                }
            }
            "continue_curve" => {
                numbers!(continue_curve_pending, "Degree" => degree);
            }
            "continue_interp" => {
                numbers!(continue_interp_pending, "Degree" => degree);
            }
            "control_curve" => {
                numbers!(control_curve_pending, "Degree" => degree);
            }
            "corner" => {
                numbers!(corner_pending, "Radius" => radius, "Distance" => distance);
            }
            "cross_section" => {
                numbers!(cross_section_pending, "Count" => count, "Spacing" => spacing);
            }
            "crv_seam" => {
                numbers!(crv_seam_pending, "Seam" => fraction);
            }
            "surface_soft_edit" => {
                let Some(pending) = &self.soft_edit_pending else {
                    return;
                };
                match name {
                    "U" => option.label = numeric_label("U", pending.base[0]),
                    "V" => option.label = numeric_label("V", pending.base[1]),
                    "Dx" => option.label = numeric_label("Dx", pending.delta[0]),
                    "Dy" => option.label = numeric_label("Dy", pending.delta[1]),
                    "Dz" => option.label = numeric_label("Dz", pending.delta[2]),
                    "UDistance" => option.label = format!("UDistance={}", pending.u_distance),
                    "VDistance" => option.label = format!("VDistance={}", pending.v_distance),
                    "Copy" => flag!(pending.copy),
                    "FixEdges" => flag!(pending.fix_edges),
                    "DirConstraint" => {
                        option.kind = Kind::Choice;
                        option.label = format!("DirConstraint={}", pending.constraint.label());
                    }
                    _ => {}
                }
            }
            "curve_soft_edit" => {
                numbers!(curve_soft_edit_pending, "Index" => index);
                if name == "Point"
                    && let Some(p) = &self.curve_soft_edit_pending
                    && p.has_target
                {
                    let [x, y, z] = p.target;
                    option.label = format!("Point={x},{y},{z}");
                }
            }
            "divide" => {
                numbers!(divide_pending, "Count" => count);
            }
            "ellipse" => {
                numbers!(ellipse_pending, "Degree" => degree, "PointCount" => point_count);
                optional_numbers!(ellipse_pending, "RadiusX" => radius_x, "RadiusY" => radius_y);
                if let Some(p) = &self.ellipse_pending {
                    // Toggles keep their value; construction modes stay plain words and
                    // the current mode is the prompt (`Center of ellipse`, ...).
                    match name {
                        "MarkFoci" => flag!(p.mark_foci),
                        "Deformable" => flag!(p.deformable),
                        "Approx" => flag!(p.deformable),
                        _ => {}
                    }
                }
            }
            "extend_curve" => {
                numbers!(extend_curve_pending, "Length" => length);
            }
            "extrude_surface" => {
                numbers!(extrude_surface_pending, "Height" => height);
            }
            "fillet_corners" => {
                numbers!(fillet_corners_pending, "Radius" => radius);
            }
            "fit" => {
                numbers!(fit_pending, "Tolerance" => tolerance);
            }
            "refit_srf" => {
                numbers!(refit_srf_pending, "Tolerance" => tolerance);
            }
            "heightfield" => {
                numbers!(heightfield_pending, "Height" => height, "Size" => size);
                if name == "File"
                    && let Some(p) = &self.heightfield_pending
                {
                    option.label = format!("File={}", p.file.as_deref().unwrap_or(""));
                }
            }
            "helix" => {
                numbers!(helix_pending, "Height" => height, "Turns" => turns);
                optional_numbers!(helix_pending, "Radius" => radius);
                if name == "Axis"
                    && let Some([x, y, z]) = self.helix_pending.as_ref().and_then(|p| p.axis)
                {
                    option.label = format!("Axis={x},{y},{z}");
                }
            }
            "interp" => {
                numbers!(interp_pending, "Degree" => degree);
            }
            "intersect" => {
                numbers!(intersect_pending, "Tolerance" => tolerance);
            }
            "isocurve" => {
                if let Some(p) = &self.isocurve_pending {
                    let active = match p.iso {
                        lamynus_core::surface_kernel::SurfaceIso::U => "U",
                        lamynus_core::surface_kernel::SurfaceIso::V => "V",
                    };
                    option.label = if name == active {
                        format!("{name}={}", p.value)
                    } else {
                        option.label.clone()
                    };
                }
            }
            "offset_curve" => {
                numbers!(offset_curve_pending, "Distance" => distance);
            }
            "offset_normal" => {
                numbers!(offset_normal_pending, "Distance" => distance);
            }
            "offset_on_surface" => {
                numbers!(offset_on_surface_pending, "Distance" => distance);
            }
            "polygon" => {
                numbers!(polygon_pending, "Sides" => sides);
                if let Some(p) = &self.polygon_pending {
                    match name {
                        "Circumscribed" => flag!(p.circumscribed),
                        "Inscribed" => flag!(!p.circumscribed),
                        _ => {}
                    }
                }
            }
            "project" => {
                if name == "Direction"
                    && let Some([x, y, z]) = self.project_pending.as_ref().and_then(|p| p.direction)
                {
                    option.label = format!("Direction={x},{y},{z}");
                }
            }
            "pull" => {
                numbers!(pull_pending, "Tolerance" => tolerance);
            }
            "rebuild" => {
                numbers!(rebuild_pending, "Degree" => degree, "Points" => points);
            }
            "rect" => {
                if let Some(p) = &self.rect_pending {
                    match name {
                        "Square" => flag!(p.square),
                        "Vertical" | "3Point" | "Center" => mode!(p.mode),
                        "Length" => {
                            option.label = numeric_label(
                                name,
                                if matches!(p.mode, "ThreePoint" | "Vertical") {
                                    p.height
                                } else {
                                    p.width
                                },
                            )
                        }
                        _ => {}
                    }
                }
            }
            "solid" => {
                if let Some(p) = &self.solid_pending {
                    if matches!(option.activation, Activation::Submit(command) if command.starts_with("Mode="))
                    {
                        option.kind = Kind::Choice;
                        // Box and Sphere name their modes as plain prompt words; the
                        // current mode is the prompt, so only the others are options.
                        option.label = name.to_owned();
                    }
                    match name {
                        "MarkFoci" if p.feature == "LAMYNUS-SOLID-013" => flag!(p.ellipsoid_mark_foci),
                        "Diameter" if p.feature == "LAMYNUS-SOLID-011" => flag!(p.pipe_diameter),
                        "Diameter" if matches!(p.feature, "LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-016" | "LAMYNUS-SOLID-019" | "LAMYNUS-SOLID-017") => flag!(p.cone_diameter),
                        "Area" if matches!(p.feature, "LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-017" | "LAMYNUS-SOLID-019") => flag!(p.cone_area),
                        "Solid" if matches!(p.feature, "LAMYNUS-SOLID-020" | "LAMYNUS-SOLID-016" | "LAMYNUS-SOLID-019" | "LAMYNUS-SOLID-018") => flag!(p.cone_flags.solid()),
                        "BothSides" if p.feature == "LAMYNUS-SOLID-017" => flag!(p.cone_flags.both_sides()),
                        "Thick" if p.feature == "LAMYNUS-SOLID-011" => flag!(p.pipe_thick),
                        "ShapeBlending=Global" if p.feature == "LAMYNUS-SOLID-011" => {
                            option.label = format!("ShapeBlending=Global ({})", yes_no(p.pipe_global));
                        }
                        "Cap" if p.feature == "LAMYNUS-SOLID-011" => {
                            option.kind = Kind::Choice;
                            option.label = format!("Cap={}", if p.pipe_round { "Round" } else if p.pipe_capped { "Flat" } else { "None" });
                        }
                        "DeleteInput" if matches!(p.feature, "LAMYNUS-SOLID-001" | "LAMYNUS-SOLID-002" | "LAMYNUS-SOLID-003" | "LAMYNUS-SOLID-004" | "SolidBooleanSplit" | "SolidCreateSolid") => flag!(p.difference_delete_input),
                        "Copy" if p.feature == "LAMYNUS-SOLID-006" => flag!(p.extract_copy),
                        "NextRadius" if p.feature == "LAMYNUS-SOLID-007" => option.label = numeric_label(name, p.fillet_radius.map(|v| v / self.document().page_unit.factor())),
                        "CurrentRadius" if p.feature == "LAMYNUS-SOLID-007" => option.label = numeric_label(name, self.solid_fillet_current_radius().map(|v| v / self.document().page_unit.factor())),
                        "Thickness" if p.feature == "LAMYNUS-SOLID-029" => option.label = numeric_label(name, p.shell_thickness),
                        "ShowRadius" if p.feature == "LAMYNUS-SOLID-007" => flag!(p.fillet_show_radius),
                        "LinkHandles" if p.feature == "LAMYNUS-SOLID-007" => flag!(p.fillet_link_handles),
                        "OutputLayer" if p.feature == "LAMYNUS-SOLID-006" => {
                            option.label = format!("OutputLayer={}", if p.extract_input_layer { "Input" } else { "Current" });
                        }
                        "Union" | "Difference" | "ReverseDifference" | "Intersection" | "InversionIntersection" if p.feature == "LAMYNUS-SOLID-004" => {
                            if let Some(active) = self.solid_boolean_two_preview_mode() {
                                option.label = format!("{name} ({})", yes_no(name == active));
                            }
                        }
                        "Width" => option.label = numeric_label(name, p.box_width),
                        "Length" => option.label = format!("Length={}", p.box_length),
                        "Solution=1" | "Solution=2" => {
                            option.label = format!(
                                "{name} ({})",
                                yes_no(name == format!("Solution={}", p.sphere_solution()))
                            );
                        }
                        _ => {}
                    }
                }
            }
            "spiral" => {
                numbers!(spiral_pending, "Height" => height, "Turns" => turns);
                optional_numbers!(spiral_pending, "StartRadius" => start_radius, "EndRadius" => end_radius);
                if name == "Axis"
                    && let Some([x, y, z]) = self.spiral_pending.as_ref().and_then(|p| p.axis)
                {
                    option.label = format!("Axis={x},{y},{z}");
                }
            }
            "through_points" => {
                numbers!(through_points_pending, "Degree" => degree);
                if let Some(p) = &self.through_points_pending {
                    match name {
                        "Closed" => flag!(p.closed),
                        "Open" => flag!(!p.closed),
                        _ => {}
                    }
                }
            }
            "to_lines" => {
                numbers!(to_lines_pending, "Count" => count);
            }
            "tween_curves" => {
                numbers!(tween_curves_pending, "Count" => count);
            }
            _ => {}
        }
    }
}

impl Controller {
    fn cutter_number_opt(
        &self,
        owner: &'static str,
        name: &'static str,
        draft: &'static str,
        value: f64,
    ) -> CommandOption {
        let mut opt = descriptor(owner, name, draft);
        opt.kind = Kind::Number;
        opt.label = format!("{name}={value:.2}");
        opt.value = crate::command_options::CommandValue::Number(Some(value));
        opt.id.run = self.command_run;
        opt
    }

    fn cutter_toggle_opt(
        &self,
        owner: &'static str,
        name: &'static str,
        flag: bool,
        on_cmd: &'static str,
        off_cmd: &'static str,
    ) -> CommandOption {
        let mut opt = descriptor(owner, name, if flag { off_cmd } else { on_cmd });
        opt.kind = Kind::Toggle;
        opt.label = format!("{name}={}", yes_no(flag));
        opt.value = crate::command_options::CommandValue::Flag(flag);
        opt.id.run = self.command_run;
        opt
    }

    fn cutter_choice_opt(
        &self,
        owner: &'static str,
        name: &'static str,
        current: &'static str,
        next_cmd: &'static str,
    ) -> CommandOption {
        let mut opt = descriptor(owner, name, next_cmd);
        opt.kind = Kind::Choice;
        opt.label = format!("{name}={current}");
        opt.value = crate::command_options::CommandValue::Choice(current);
        opt.id.run = self.command_run;
        opt
    }

    fn cutter_action_opt(
        &self,
        owner: &'static str,
        name: &'static str,
        cmd: &'static str,
    ) -> CommandOption {
        let mut opt = descriptor(owner, name, cmd);
        opt.kind = Kind::Action;
        opt.id.run = self.command_run;
        opt
    }

    fn gem_cutter_command_options(&self) -> Vec<CommandOption> {
        let Some(s) = &self.gem_cutters else {
            return Vec::new();
        };
        let owner = "gem_cutters";
        let mut opts = Vec::new();
        match s.tool {
            super::gem_cutters::CutterTool::GemCutter => {
                let next_mode = match s.params.mode {
                    lamynus_core::cutters::gem::CutterMode::Gem => "Mode=Azure",
                    lamynus_core::cutters::gem::CutterMode::Azure => "Mode=Advanced",
                    lamynus_core::cutters::gem::CutterMode::Advanced => "Mode=Gem",
                };
                opts.push(self.cutter_choice_opt(owner, "Mode", s.params.mode.label(), next_mode));
                opts.push(self.cutter_number_opt(
                    owner,
                    "LowerSeatDepth",
                    "LowerSeatDepth=",
                    s.params.lower_seat_depth_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "LowerTaper",
                    "LowerTaper=",
                    s.params.lower_taper_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "GirdleWidth",
                    "GirdleWidth=",
                    s.params.girdle_width_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "UpperHeight",
                    "UpperHeight=",
                    s.params.upper_height_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ZOffset",
                    "ZOffset=",
                    s.params.z_offset_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Clearance",
                    "Clearance=",
                    s.params.clearance_mm,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "Rebuild",
                    s.params.rebuild,
                    "Rebuild=Yes",
                    "Rebuild=No",
                ));
            }
            super::gem_cutters::CutterTool::GemCutterLibrary => {
                opts.push(self.cutter_choice_opt(
                    owner,
                    "Preset",
                    s.library.preset.label(),
                    "Preset=",
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ScaleX",
                    "ScaleX=",
                    s.library.scale_x_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ScaleY",
                    "ScaleY=",
                    s.library.scale_y_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ZScale",
                    "ZScale=",
                    s.library.z_scale_percent,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ZOffset",
                    "ZOffset=",
                    s.library.z_offset_mm,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "DrawAll",
                    s.library.draw_all,
                    "DrawAll=Yes",
                    "DrawAll=No",
                ));
            }
        }
        opts.push(self.cutter_choice_opt(
            owner,
            "Boolean",
            s.boolean.label(),
            if s.boolean.cuts() {
                "Boolean=Off"
            } else {
                "Boolean=On"
            },
        ));
        opts.push(self.cutter_choice_opt(
            owner,
            "Preserve",
            s.keep.label(),
            if s.keep.keeps() {
                "Preserve=No"
            } else {
                "Preserve=Yes"
            },
        ));
        opts.push(self.cutter_action_opt(owner, "Surface", "Surface"));
        opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
        opts.push(self.cutter_action_opt(owner, "Apply", "Enter"));
        assign_shortcuts(&mut opts);
        opts
    }

    fn row_cutter_command_options(&self) -> Vec<CommandOption> {
        let Some(s) = &self.row_cutters else {
            return Vec::new();
        };
        let owner = "row_cutters";
        let mut opts = Vec::new();
        match s.tool {
            super::channel_cutters::RowTool::ChannelBuilder => {
                opts.push(self.cutter_number_opt(owner, "Width", "Width=", s.channel.width_mm));
                opts.push(self.cutter_number_opt(owner, "Depth", "Depth=", s.channel.depth_mm));
                opts.push(self.cutter_number_opt(owner, "Height", "Height=", s.channel.height_mm));
                opts.push(self.cutter_number_opt(
                    owner,
                    "ZOffset",
                    "ZOffset=",
                    s.channel.z_offset_mm,
                ));
                opts.push(self.cutter_choice_opt(
                    owner,
                    "CapA",
                    s.channel.start.label(),
                    "CapA=",
                ));
                opts.push(self.cutter_choice_opt(
                    owner,
                    "CapB",
                    s.channel.end.label(),
                    "CapB=",
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "Closed",
                    s.channel.closed,
                    "Closed=Yes",
                    "Closed=No",
                ));
            }
            super::channel_cutters::RowTool::MicroProng => {
                let next_mode = match s.microprong.mode {
                    lamynus_core::cutters::microprong::MicroProngMode::Standard => "Mode=Middle",
                    lamynus_core::cutters::microprong::MicroProngMode::Middle => "Mode=Basic",
                    lamynus_core::cutters::microprong::MicroProngMode::Basic => "Mode=Standard",
                };
                opts.push(self.cutter_choice_opt(
                    owner,
                    "Mode",
                    s.microprong.mode.label(),
                    next_mode,
                ));
                opts.push(self.cutter_number_opt(owner, "Drop", "Drop=", s.microprong.drop_mm));
                opts.push(self.cutter_number_opt(
                    owner,
                    "MiddleWidth",
                    "MiddleWidth=",
                    s.microprong.middle_width_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Length",
                    "Length=",
                    s.microprong.length_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Start",
                    "Start=",
                    s.microprong.start_width_mm,
                ));
                opts.push(self.cutter_number_opt(owner, "End", "End=", s.microprong.end_width_mm));
            }
            super::channel_cutters::RowTool::BrightCutChannel => {
                opts.push(self.cutter_number_opt(owner, "Depth", "Depth=", s.bright.depth_mm));
                opts.push(self.cutter_number_opt(
                    owner,
                    "CutHeight",
                    "CutHeight=",
                    s.bright.height_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Outside",
                    "Outside=",
                    s.bright.outside_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Spacing",
                    "Spacing=",
                    s.bright.spacing_mm,
                ));
                opts.push(self.cutter_number_opt(owner, "Taper", "Taper=", s.bright.taper_mm));
            }
            super::channel_cutters::RowTool::BrightCutter => {
                opts.push(self.cutter_number_opt(
                    owner,
                    "Rotation",
                    "Rotation=",
                    s.bright.rotation_deg,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "CutAngle",
                    "CutAngle=",
                    s.bright.angle_deg,
                ));
                opts.push(self.cutter_number_opt(owner, "Depth", "Depth=", s.bright.depth_mm));
                opts.push(self.cutter_number_opt(
                    owner,
                    "CutHeight",
                    "CutHeight=",
                    s.bright.height_mm,
                ));
                opts.push(self.cutter_number_opt(owner, "Length", "Length=", s.bright.length_mm));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Scale2D",
                    "Scale2D=",
                    s.bright.scale_2d_percent,
                ));
            }
        }
        opts.push(self.cutter_choice_opt(
            owner,
            "Boolean",
            s.boolean.label(),
            if s.boolean.cuts() {
                "Boolean=Off"
            } else {
                "Boolean=On"
            },
        ));
        opts.push(self.cutter_choice_opt(
            owner,
            "Preserve",
            s.keep.label(),
            if s.keep.keeps() {
                "Preserve=No"
            } else {
                "Preserve=Yes"
            },
        ));
        opts.push(self.cutter_action_opt(owner, "Surface", "Surface"));
        opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
        opts.push(self.cutter_action_opt(owner, "Apply", "Enter"));
        assign_shortcuts(&mut opts);
        opts
    }

    fn ring_cutter_command_options(&self) -> Vec<CommandOption> {
        let Some(s) = &self.ring_cutters else {
            return Vec::new();
        };
        let owner = "ring_cutters";
        let mut opts = Vec::new();
        match s.tool {
            super::ring_cutters::RingCutterTool::CutToFingerRail => {
                opts.push(self.cutter_number_opt(
                    owner,
                    "Length",
                    "Length=",
                    s.finger.params.extrude_length_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Clearance",
                    "Clearance=",
                    s.finger.params.clearance_mm,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "KeepCutter",
                    s.finger.params.keep_cutter,
                    "KeepCutter=Yes",
                    "KeepCutter=No",
                ));
                opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
                opts.push(self.cutter_action_opt(owner, "Apply", "Enter"));
            }
            super::ring_cutters::RingCutterTool::PlaneAndCube => {
                opts.push(self.cutter_choice_opt(
                    owner,
                    "Kind",
                    s.plane_cube.params.kind.label(),
                    "Kind=",
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Size",
                    "Size=",
                    s.plane_cube.params.size_mm,
                ));
                opts.push(self.cutter_number_opt(
                    owner,
                    "Thickness",
                    "Thickness=",
                    s.plane_cube.params.plane_thickness_mm,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "Boolean",
                    s.plane_cube.boolean_cut,
                    "Boolean=Yes",
                    "Boolean=No",
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "KeepCutter",
                    s.plane_cube.keep_cutter,
                    "KeepCutter=Yes",
                    "KeepCutter=No",
                ));
                opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
                opts.push(self.cutter_action_opt(owner, "Apply", "Enter"));
            }
            super::ring_cutters::RingCutterTool::QuadFlip => {
                let next_q = match s.quad_flip.params.quadrant {
                    lamynus_core::cutters::plane_cube::CutterQuad::Q1 => "Quad=Q2",
                    lamynus_core::cutters::plane_cube::CutterQuad::Q2 => "Quad=Q3",
                    lamynus_core::cutters::plane_cube::CutterQuad::Q3 => "Quad=Q4",
                    lamynus_core::cutters::plane_cube::CutterQuad::Q4 => "Quad=Q1",
                };
                opts.push(self.cutter_choice_opt(
                    owner,
                    "Quad",
                    s.quad_flip.params.quadrant.short_label(),
                    next_q,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "SplitAtF4",
                    s.quad_flip.params.split_at_f4,
                    "SplitAtF4=Yes",
                    "SplitAtF4=No",
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "JoinSolid",
                    s.quad_flip.params.join_solid,
                    "JoinSolid=Yes",
                    "JoinSolid=No",
                ));
                opts.push(self.cutter_action_opt(owner, "Apply", "Apply"));
                if !s.last_committed_ids.is_empty() {
                    opts.push(self.cutter_action_opt(owner, "Select", "Select"));
                }
                if s.undo_len_at_commit.is_some() {
                    opts.push(self.cutter_action_opt(owner, "Undo", "Undo"));
                }
                opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
            }
            super::ring_cutters::RingCutterTool::BooleanBuilder => {
                let next_op = match s.boolean_builder.params.op {
                    lamynus_core::cutters::boolean_builder::BooleanBuilderOp::Difference => "Op=Union",
                    lamynus_core::cutters::boolean_builder::BooleanBuilderOp::Union => {
                        "Op=Intersection"
                    }
                    lamynus_core::cutters::boolean_builder::BooleanBuilderOp::Intersection => {
                        "Op=Difference"
                    }
                };
                opts.push(self.cutter_choice_opt(
                    owner,
                    "Op",
                    s.boolean_builder.params.op.label(),
                    next_op,
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "KeepCutter",
                    s.boolean_builder.params.keep_cutter,
                    "KeepCutter=Yes",
                    "KeepCutter=No",
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "OneByOne",
                    s.boolean_builder.params.one_by_one,
                    "OneByOne=Yes",
                    "OneByOne=No",
                ));
                opts.push(self.cutter_toggle_opt(
                    owner,
                    "ForceBoolean",
                    s.boolean_builder.params.force_boolean,
                    "ForceBoolean=Yes",
                    "ForceBoolean=No",
                ));
                opts.push(self.cutter_action_opt(owner, "DoBoolean", "Apply"));
                if s.undo_len_at_commit.is_some() {
                    opts.push(self.cutter_action_opt(owner, "UndoBoolean", "Undo"));
                }
                opts.push(self.cutter_action_opt(owner, "Reset", "Reset"));
            }
        }
        assign_shortcuts(&mut opts);
        opts
    }

    fn bezel_cutter_command_options(&self) -> Vec<CommandOption> {
        let Some(pending) = &self.head_pending else {
            return Vec::new();
        };
        let super::head_commands::HeadDraft::Scallop {
            params,
            boolean,
            keep,
            ..
        } = &pending.draft
        else {
            return Vec::new();
        };
        let owner = "bezel_cutter";
        let mut opts = vec![
            self.cutter_number_opt(owner, "Count", "Count=", params.count as f64),
            self.cutter_number_opt(owner, "Depth", "Depth=", params.depth_mm),
            self.cutter_number_opt(owner, "Offset", "Offset=", params.offset_mm),
            self.cutter_number_opt(owner, "Angle", "Angle=", params.angle_deg),
            self.cutter_choice_opt(
                owner,
                "Boolean",
                boolean.label(),
                if boolean.cuts() {
                    "Boolean=Off"
                } else {
                    "Boolean=On"
                },
            ),
            self.cutter_choice_opt(
                owner,
                "Preserve",
                keep.label(),
                if keep.keeps() {
                    "Preserve=No"
                } else {
                    "Preserve=Yes"
                },
            ),
            self.cutter_action_opt(owner, "Surface", "Surface"),
            self.cutter_action_opt(owner, "Reset", "Reset"),
            self.cutter_action_opt(owner, "Apply", "Enter"),
        ];
        assign_shortcuts(&mut opts);
        opts
    }

    fn head_command_options(&self) -> Vec<CommandOption> {
        let mut options: Vec<CommandOption> = self
            .head_option_tokens()
            .into_iter()
            .map(|(label, command)| {
                let submit = if command.is_empty() && label.eq_ignore_ascii_case("Cancel") {
                    "Cancel"
                } else {
                    command
                };
                let mut option = descriptor("head", label, submit);
                option.id.run = self.command_run;
                option
            })
            .collect();
        assign_shortcuts(&mut options);
        options
    }

    fn gem_session_command_options(&self) -> Vec<CommandOption> {
        use super::gem::GemTool;
        let Some(session) = &self.gem_session else {
            return Vec::new();
        };
        let tokens: &[(&str, &str)] = match session.tool {
            GemTool::Loader => &[
                ("Shape=", "Shape="),
                ("Cut=", "Cut="),
                ("Size=", "Size="),
                ("Length=", "Length="),
                ("Width=", "Width="),
                ("Depth=", "Depth="),
                ("Origin=", "Origin="),
                ("Material=", "Material="),
                ("BRep=", "BRep="),
                ("OnSurface", "OnSurface"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemTool::Emerald | GemTool::Baguette => &[
                ("Length=", "Length="),
                ("Width=", "Width="),
                ("Depth=", "Depth="),
                ("Girdle=", "Girdle="),
                ("Origin=", "Origin="),
                ("Material=", "Material="),
                ("BRep=", "BRep="),
                ("Reset", "Reset"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemTool::Custom => &[
                ("Cut=", "Cut="),
                ("Facets=", "Facets="),
                ("CrownAngle=", "CrownAngle="),
                ("CrownHeight=", "CrownHeight="),
                ("PavilionDepth=", "PavilionDepth="),
                ("Origin=", "Origin="),
                ("Material=", "Material="),
                ("BRep=", "BRep="),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemTool::Positioner => &[
                ("Move=", "Move="),
                ("Rotate=", "Rotate="),
                ("Scale=", "Scale="),
                ("Duplicate=", "Duplicate="),
                ("+", "+"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
        };
        self.build_token_options("gem", tokens)
    }

    fn gem_placement_command_options(&self) -> Vec<CommandOption> {
        use super::gem_placement::GemPlacementTool;
        let Some(session) = &self.gem_placement else {
            return Vec::new();
        };
        let tokens: &[(&str, &str)] = match session.tool {
            GemPlacementTool::OnCurve => &[
                ("Size=", "Size="),
                ("Spacing=", "Spacing="),
                ("Start=", "Start="),
                ("End=", "End="),
                ("Count=", "Count="),
                ("CuletDir=", "CuletDir="),
                ("ShowProngs=", "ShowProngs="),
                ("ProngMode=", "ProngMode="),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::OnCurveAdvanced
            | GemPlacementTool::CountOnCurve
            | GemPlacementTool::ListOnCurve
            | GemPlacementTool::OnCurveMulti => &[
                ("Size=", "Size="),
                ("Spacing=", "Spacing="),
                ("Start=", "Start="),
                ("End=", "End="),
                ("Count=", "Count="),
                ("CuletDir=", "CuletDir="),
                ("Mirror=", "Mirror="),
                ("Close=", "Close="),
                ("Reset", "Reset"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::OnSurface => &[
                ("Size=", "Size="),
                ("Spacing=", "Spacing="),
                ("Angle=", "Angle="),
                ("VerticalOffset=", "VerticalOffset="),
                ("Flip=", "Flip="),
                ("Reset", "Reset"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::Follow => &[
                ("NorthAxis=", "NorthAxis="),
                ("Z", "Z"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::Flow => &[
                ("Copy=", "Copy="),
                ("Rigid=", "Rigid="),
                ("Stretch=", "Stretch="),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::Splop => &[
                ("Copy=", "Copy="),
                ("Rigid=", "Rigid="),
                ("ReferenceRadius=", "ReferenceRadius="),
                ("TargetRadius=", "TargetRadius="),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::Profile => &[
                ("Width=", "Width="),
                ("Height=", "Height="),
                ("Add", "Add"),
                ("Reset", "Reset"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::Guides => &[
                ("BezelProfile=", "BezelProfile="),
                ("ProngPoints=", "ProngPoints="),
                ("Culet=", "Culet="),
                ("North=", "North="),
                ("Reset", "Reset"),
                ("Enter", ""),
                ("Cancel", "Cancel"),
            ],
            GemPlacementTool::RefreshLinks => &[("Enter", ""), ("Cancel", "Cancel")],
        };
        let mut options = self.build_token_options("gem_placement", tokens);
        // Follow handles Z in the viewport. The CMD token stays clickable and a typed Z
        // is submitted with Enter, like other text in the focused editor.
        if session.tool == GemPlacementTool::Follow
            && let Some(cycle) = options.iter_mut().find(|option| option.id.name == "Z")
        {
            cycle.shortcut = None;
        }
        options
    }

    fn gem_cluster_command_options(&self) -> Vec<CommandOption> {
        use super::gem_cluster::ClusterTool;
        let Some(session) = &self.gem_cluster else {
            return Vec::new();
        };
        let tokens: &[(&str, &str)] = match session.tool {
            ClusterTool::Halo => &[
                ("Length=", "Length="),
                ("Width=", "Width="),
                ("Spacing=", "Spacing="),
                ("Count=", "Count="),
                ("FromCenter=", "FromCenter="),
                ("Height=", "Height="),
                ("Angle=", "Angle="),
                ("Metal=", "Metal="),
                ("ProngsMeshed=", "ProngsMeshed="),
                ("BRep=", "BRep="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            ClusterTool::Cluster => &[
                ("Length=", "Length="),
                ("Width=", "Width="),
                ("Count=", "Count="),
                ("XY=", "XY="),
                ("Z=", "Z="),
                ("Start=", "Start="),
                ("Bezels=", "Bezels="),
                ("AddGems", "AddGems"),
                ("AddBezels", "AddBezels"),
                ("AddProngs", "AddProngs"),
                ("SelectStage", "SelectStage"),
                ("UndoStage", "UndoStage"),
                ("EdgeProfile=", "EdgeProfile="),
                ("BezelHeightPercent=", "BezelHeightPercent="),
                ("BezelDiameterPercent=", "BezelDiameterPercent="),
                ("GirdleDistance=", "GirdleDistance="),
                ("Prongs=", "Prongs="),
                ("BRep=", "BRep="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            ClusterTool::Channel | ClusterTool::Tapered | ClusterTool::Between => &[
                ("Length=", "Length="),
                ("Width=", "Width="),
                ("Spacing=", "Spacing="),
                ("Taper=", "Taper="),
                ("Banking=", "Banking="),
                ("Flip=", "Flip="),
                ("BRep=", "BRep="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            ClusterTool::Orient => &[
                ("ScaleToGem=", "ScaleToGem="),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
        };
        if session.tool == ClusterTool::Channel {
            let mut tokens = tokens.to_vec();
            let apply = tokens.iter().position(|(label, _)| *label == "Apply").unwrap_or(tokens.len());
            tokens.splice(apply..apply, [
                ("Lengths=", "Lengths="), ("Aspect=", "Aspect="), ("Angles=", "Angles="), ("ChangeStart", "ChangeStart"),
            ]);
            return self.build_token_options("gem_cluster", &tokens);
        }
        self.build_token_options("gem_cluster", tokens)
    }

    fn gem_pave_command_options(&self) -> Vec<CommandOption> {
        use super::gem_pave::PaveTool;
        let Some(session) = &self.gem_pave else {
            return Vec::new();
        };
        let tokens: &[(&str, &str)] = match session.tool {
            PaveTool::Auto | PaveTool::Manual => &[
                ("Pattern=", "Pattern="),
                ("Base=", "Base="),
                ("Min=", "Min="),
                ("Max=", "Max="),
                ("Spacing=", "Spacing="),
                ("Count=", "Count="),
                ("Flip=", "Flip="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            PaveTool::Azure => &[
                ("Depth=", "Depth="),
                ("Size=", "Size="),
                ("Through=", "Through="),
                ("Seat=", "Seat="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            PaveTool::Prong => &[
                ("Height=", "Height="),
                ("Drop=", "Drop="),
                ("Fillet=", "Fillet="),
                ("Taper=", "Taper="),
                ("Shared=", "Shared="),
                ("Unshared=", "Unshared="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            PaveTool::Sphere => &[
                ("Radius=", "Radius="),
                ("Size=", "Size="),
                ("Count=", "Count="),
                ("Removal=", "Removal="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            PaveTool::Springs => &[
                ("Spacing=", "Spacing="),
                ("Iterations=", "Iterations="),
                ("Strength=", "Strength="),
                ("Resize=", "Resize="),
                ("Reset", "Reset"),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
        };
        self.build_token_options("gem_pave", tokens)
    }

    fn gem_edits_command_options(&self) -> Vec<CommandOption> {
        use super::gem_edits::GemEditsTool;
        let Some(session) = &self.gem_edits else {
            return Vec::new();
        };
        let tokens: &[(&str, &str)] = match session.tool {
            GemEditsTool::Control => &[
                ("Cut=", "Cut="),
                ("Shape=", "Shape="),
                ("Size=", "Size="),
                ("Material=", "Material="),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            GemEditsTool::Match => &[("Mask=", "Mask="), ("Apply", "Apply"), ("Cancel", "Cancel")],
            GemEditsTool::SaveStyle => &[
                ("Name=", "Name="),
                ("Feature=", "Feature="),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            GemEditsTool::LoadStyle => &[
                ("Name=", "Name="),
                ("File=", "File="),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            GemEditsTool::Reporter => &[
                ("Density=", "Density="),
                ("File=", "File="),
                ("Apply", "Apply"),
                ("Cancel", "Cancel"),
            ],
            GemEditsTool::Map | GemEditsTool::History | GemEditsTool::Links => {
                &[("File=", "File="), ("Apply", "Apply"), ("Cancel", "Cancel")]
            }
            GemEditsTool::Update => &[("Apply", "Apply"), ("Cancel", "Cancel")],
        };
        self.build_token_options("gem_edits", tokens)
    }

    fn build_token_options(
        &self,
        owner: &'static str,
        tokens: &[(&'static str, &'static str)],
    ) -> Vec<CommandOption> {
        let mut options: Vec<CommandOption> = tokens
            .iter()
            .map(|&(label, command)| {
                let mut option = descriptor(owner, label, command);
                option.id.run = self.command_run;
                option
            })
            .collect();
        assign_shortcuts(&mut options);
        options
    }
}
