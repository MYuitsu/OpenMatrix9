// SPDX-License-Identifier: LGPL-2.1-or-later
//! Typed command-line input for pending geometry commands, including options and points.
//!
//! The registry resolves idle command names. Active commands own their input.
use super::*;

impl Controller {
    pub(super) fn submit_geometry_text(&mut self, text: &str) -> Result<()> {
        if text.len() > 4096 {
            return Err(Error::Budget("command input"));
        }
        let text = text.trim();
        if matches!(
            self.top11_pending,
            Some(
                super::top11::Top11Pending::Duplicate { .. }
                    | super::top11::Top11Pending::Mirror { .. }
                    | super::top11::Top11Pending::Move { .. }
                    | super::top11::Top11Pending::Rotate { .. }
                    | super::top11::Top11Pending::SplitPoint { .. }
                    | super::top11::Top11Pending::SplitIso { .. }
                    | super::top11::Top11Pending::TrimMany {
                        fractions: Some(_),
                        ..
                    }
                    | super::top11::Top11Pending::TrimMutual { .. }
            )
        ) {
            let plane = self.input_plane();
            let input = lamynus_core::coords::parse_input(text, self.document().page_unit)?;
            let point =
                lamynus_core::coords::resolve_with_base(input, Some(&plane), self.relative_base())?;
            return self.accept_world_point(point.xyz());
        }
        if let Some(result) = self.submit_measure_text(text) {
            return result;
        }
        if let Some(result) = self.submit_annotation_text(text) {
            return result;
        }
        if let Some(result) = self.submit_transform_text(text) {
            return result;
        }
        if self.slash_pending.is_some() {
            let point_text = text
                .strip_prefix("First=")
                .or_else(|| text.strip_prefix("Second="))
                .or_else(|| text.strip_prefix("first="))
                .or_else(|| text.strip_prefix("second="))
                .unwrap_or(text);
            let values: Vec<f64> = point_text
                .split(',')
                .map(|value| value.trim().parse::<f64>())
                .collect::<std::result::Result<_, _>>()
                .map_err(|_| Error::Invalid("slash point"))?;
            if values.len() != 3 || values.iter().any(|value| !value.is_finite()) {
                return Err(Error::Invalid("slash point"));
            }
            return self.accept_world_point([values[0], values[1], values[2]]);
        }
        if self.history_options_pending.is_some() {
            return self.submit_history_options_text(text);
        }
        if self.fillet_pending.is_some() {
            return self.submit_fillet_text(text);
        }
        if self.variable_chamfer_pending.is_some() {
            return self.submit_variable_chamfer_text(text);
        }
        if self.chamfer_pending.is_some() {
            return self.submit_chamfer_text(text);
        }
        if self.variable_blend_pending.is_some() {
            return self.submit_variable_blend_text(text);
        }
        if self.shrink_pending.is_some() {
            return self.submit_shrink_text(text);
        }
        if self.variable_offset_pending.is_some() {
            return self.submit_variable_offset_text(text);
        }
        if self.extrude_all_pending.is_some() {
            return self.submit_extrude_all_text(text);
        }
        if self.tangent_pending.is_some() {
            return self.submit_tangent_text(text);
        }
        if self.split_pending.is_some() {
            return self.submit_split_text(text);
        }
        if self.extend_pending.is_some() {
            return self.submit_extend_text(text);
        }
        if self.tween_pending.is_some() {
            return self.submit_tween_text(text);
        }
        if self.soft_edit_pending.is_some() {
            return self.submit_soft_edit_text(text);
        }
        if self.seam_pending.is_some() {
            return self.submit_seam_text(text);
        }
        if self.surface_pair_pending.is_some() {
            return self.submit_surface_pair_text(text);
        }
        if self.curve_pair_pending.is_some() {
            return self.submit_curve_pair_text(text);
        }
        if self.surface_pending.is_some() {
            return self.submit_surface_text(text);
        }
        if let Some(snappy) = super::gumball::parse_snappy(text) {
            self.set_gumball_snappy(snappy);
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "Gumball",
                if snappy { "snappy" } else { "smooth" },
                None,
            );
            return Ok(());
        }
        if let Some(strength) = super::gumball::parse_drag_strength(text) {
            let strength = strength?;
            self.set_gumball_drag_strength(strength)?;
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "Gumball",
                &format!("drag strength {}%", (strength * 100.0).round()),
                None,
            );
            return Ok(());
        }
        if super::gumball::parse_restore_defaults(text) {
            self.restore_gumball_defaults();
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "Gumball",
                "defaults restored",
                None,
            );
            return Ok(());
        }
        if let Some(command) = parse_gumball_placement(text) {
            match command {
                GumballPlacement::Origin(origin) => self.relocate_gumball(Some(origin)),
                GumballPlacement::Reset => self.relocate_gumball(None),
                GumballPlacement::World => {
                    self.set_gumball_alignment(super::gumball::GumballAlignment::World)
                }
                GumballPlacement::Object => {
                    self.set_gumball_alignment(super::gumball::GumballAlignment::Object)
                }
                GumballPlacement::CPlane => {
                    self.set_gumball_alignment(super::gumball::GumballAlignment::CPlane)
                }
            }
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "Gumball",
                "gumball placement",
                None,
            );
            return Ok(());
        }
        if let Some(edit) = super::gumball_numeric::parse(text) {
            use super::gumball_numeric::NumericEdit;
            let result = match edit {
                NumericEdit::Move(delta) => self.numeric_move(delta),
                NumericEdit::Rotate(axis, degrees) => self.numeric_rotate(axis, degrees),
                NumericEdit::Scale(axis, factor) => self.numeric_scale(axis, factor),
            };
            let moved = result?;
            if self.join_history_worker_pending() {
                self.events.emit(crate::command_events::EventKind::Progress, "Gumball", "updating History", None);
                return Ok(());
            }
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "Gumball",
                &format!("applied to {moved} objects"),
                None,
            );
            return Ok(());
        }
        if let Some(count) = parse_mesh_stress(text) {
            let created = self.insert_stress_meshes(count)?;
            self.events.emit(
                crate::command_events::EventKind::Finished,
                "MeshStress",
                &format!("created {created} meshes"),
                None,
            );
            return Ok(());
        }
        if let Some(choice) = crate::layer_command::parse(text, self.document())? {
            return self.set_current_layer(choice);
        }
        if !self.is_running() {
            if text.is_empty() && self.addon_session.is_none() && self.repeat_addon_command()? {
                return Ok(());
            }
            if text.is_empty() {
                let repeat = self
                    .repeatable_last()
                    .map(str::to_owned)
                    .ok_or(Error::Missing("previous repeatable command"))?;
                return self.dispatch(&repeat, InvocationOrigin::Cmd);
            }
            return match self.resolve_typed_command(text) {
                Some("undo") => self.undo(),
                Some("redo") => self.redo(),
                Some(feature) => self.dispatch(feature, InvocationOrigin::Cmd),
                None => Err(Error::Unsupported("unknown/unavailable command")),
            };
        }
        let s = self.validate_session()?.clone();
        if text.is_empty() {
            return Err(Error::Invalid("point required"));
        }
        // Rhino p22: an option can be activated by typing its underlined letter. BothSides is the only flag
        // the implemented commands declare, so `B` toggles it through the same assignment path.
        if s.feature == LINE && text.chars().count() == 1 && text.eq_ignore_ascii_case("b") {
            self.set_both_sides(!s.both_sides)?;
            return Ok(());
        }
        if let Some(parsed) = crate::option_parser::parse_option(
            self.document().page_unit,
            &Self::line_descriptor(),
            text,
        )? {
            if s.feature != LINE {
                // A command that declares no options refuses every assignment, by
                // name: POINT has none.
                return Err(Error::Unsupported("command option"));
            }
            match parsed.value {
                crate::option_parser::OptionValue::Flag(both_sides) => {
                    self.session.as_mut().expect("session").both_sides = both_sides;
                }
                crate::option_parser::OptionValue::Number { value_mm, .. } => {
                    // `Length` fixes the end point's distance from the start; the
                    // click then chooses the direction (LAMYNUS-L3-01-02-005).
                    self.session.as_mut().expect("session").length_mm = Some(value_mm);
                }
            }
            return Ok(());
        }
        // Matrix Line: at the end prompt a bare positive number is the length; the
        // next direction pick then chooses where the endpoint goes.
        if s.feature == LINE && s.start.is_some() {
            if let Ok(value) = text.trim().parse::<f64>() {
                if value.is_finite() && value > 0.0 {
                    self.session.as_mut().expect("session").length_mm =
                        Some(value * s.unit.factor());
                    return Ok(());
                }
            }
        }
        // Typed world/local/relative input: the grammar, prompts and error labels are
        // unchanged, but a local point only becomes world through the captured frame.
        let input = lamynus_core::coords::parse_input(text, s.unit)?;
        let world =
            lamynus_core::coords::resolve_with_base(input, Some(&s.plane), self.relative_base())?;
        self.accept_world_point(world.xyz())
    }
}
