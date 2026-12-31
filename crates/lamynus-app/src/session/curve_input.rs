// SPDX-License-Identifier: LGPL-2.1-or-later
//! Shared Curve and Surface input handling for the packaged and built-in interactive commands.
use super::{AddonSession, Controller, Error, Result};
use lamynus_addon_abi::session::Input;
use lamynus_curve_tools as tools;
use lamynus_curves as draw;

pub(super) fn shortcut<'a>(session: &'a AddonSession, name: &str) -> Option<&'a str> {
    let [letter] = name.as_bytes() else {
        return None;
    };
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let tokens = &session.reply.options;
    let preferred = match (session.code.as_str(), letter.to_ascii_lowercase()) {
        (draw::INTERP | draw::CONTROL, b'c') => "Close",
        (draw::INTERP | draw::CONTROL, b's') => "Sharp",
        (draw::POLYLINE, b'c') if tokens.iter().any(|t| t.name == "Center") => "Center",
        (lamynus_surfaces::OFFSET, b'd') => "Distance",
        (lamynus_surfaces::SWEEP1 | lamynus_surfaces::SWEEP2, b'f') => "Flip",
        (lamynus_surfaces::SWEEP1 | lamynus_surfaces::SWEEP2, b'a') => "Automatic",
        (_, b'u') => "Undo",
        _ => "",
    };
    if let Some(token) = tokens.iter().find(|t| t.name == preferred) {
        return Some(&token.name);
    }
    let mut names = tokens.iter().filter(|o| {
        o.name
            .as_bytes()
            .first()
            .is_some_and(|c| c.eq_ignore_ascii_case(letter))
    });
    let first = names.next()?;
    names.next().is_none().then_some(first.name.as_str())
}

impl AddonSession {
    pub(crate) fn curve_shortcut(&self, option: &str) -> Option<char> {
        let key = option.get(..1)?;
        (shortcut(self, key) == Some(option))
            .then(|| key.as_bytes()[0].to_ascii_uppercase() as char)
    }
}

impl Controller {
    /// The translated label, key and action are derived from the same active
    /// option list. A translated label may not contain its English accelerator.
    pub(crate) fn drawing_options(&self) -> Vec<(String, String, Option<char>)> {
        let Some(s) = self
            .addon_session()
            .filter(|_| self.drawing_session_id().is_some())
        else {
            return vec![];
        };
        s.tokens(self.tr())
            .into_iter()
            .map(|(name, mut label)| {
                let key = s.curve_shortcut(&name);
                if let Some(k) = key
                    && !label.chars().any(|c| c.eq_ignore_ascii_case(&k))
                {
                    label = format!("[{k}]{label}");
                }
                (name, label, key)
            })
            .collect()
    }

    pub(crate) fn drawing_session_id(&self) -> Option<uuid::Uuid> {
        let s = self.addon_session()?;
        (s.code == tools::MEAN
            || super::surface_edit::handles_history(&s.code)
            || crate::surface_menu::is_command(&s.code)
            || crate::curve_menu::by_icon(&s.code).is_some())
        .then(|| s.prompt_token().0)
    }

    pub(crate) fn set_surface_grip(&mut self, grip: Option<(usize, bool)>) {
        if let Some(session) = self.addon_session.as_mut() {
            session.surface_grip = grip;
            session.hover_at = None;
        }
    }

    pub(crate) fn drawing_modifiers(&mut self, shift: bool, alt: bool) {
        self.curve_alt = alt;
        if let Some(s) = self.addon_session.as_mut()
            && s.drawing_modifiers != (shift, alt)
            && (crate::curve_menu::by_icon(&s.code).is_some()
                || crate::surface_menu::is_command(&s.code) || s.code == "Builder3dPrinting")
        {
            s.drawing_modifiers = (shift, alt);
            s.hover_at = None;
        }
    }

    pub(super) fn curve_closes_at(&self, points: &[[f64; 3]], point: [f64; 3]) -> bool {
        self.curve_viewport
            && !self.curve_alt
            && points.len() >= 3
            && lamynus_addon_abi::session::dist(points[0], point) * self.document().page_unit.factor()
                <= draw::AUTO_CLOSE
    }

    pub(super) fn start_local_surface(&mut self, code: &str) -> Result<()> {
        let binding =
            crate::surface_menu::by_icon(code).ok_or(Error::Missing("Surface command"))?;
        let selection = code != lamynus_surfaces::PLANE;
        self.start_interactive_session(code, binding.label, "lamynus".into(), selection, selection)
    }

    pub(super) fn start_local_curve(&mut self, code: &str) -> Result<()> {
        let binding = crate::curve_menu::by_icon(code).ok_or(Error::Missing("Curve command"))?;
        let mesh = matches!(
            code,
            tools::SKETCH
                | tools::SKETCH_SRF
                | tools::SKETCH_MESH
                | tools::ANGLE_ISO
                | tools::OFFSET_ON_SRF
                | tools::OFFSET_NORMAL
                | tools::POLY_ON_SRF
                | tools::INTERP_ON_SRF
        );
        let edges = matches!(
            code,
            tools::BLEND
                | tools::BLEND_ADJ
                | tools::ARC_BLEND
                | tools::CRV2VIEW
                | tools::CRV2VIEW_HISTORY
        );
        self.start_interactive_session(code, binding.label, "lamynus".into(), mesh, edges)
    }

    pub(crate) fn start_drawing_variant(&mut self, code: &str, option: Option<&str>) -> Result<()> {
        if self.is_running() || self.history_worker.is_some() {
            return Err(Error::Busy);
        }
        self.command_run = self.command_run.wrapping_add(1);
        self.cancel_addon_builder();
        if let Some(enabled) = self.icon_addon(code) {
            self.run_addon_command(&enabled)?;
        } else if crate::surface_menu::is_command(code) {
            self.start_local_surface(code)?;
        } else {
            self.start_local_curve(code)?;
        }
        if let Some(mode) = option {
            if !self
                .addon_session()
                .is_some_and(|s| s.reply.options.iter().any(|o| o.name == mode))
            {
                self.cancel_addon_session();
                return Err(Error::Unsupported(
                    "Drawing option unavailable in this version",
                ));
            }
            self.session_step(Input::Option {
                name: mode.to_owned(),
                value: None,
            })?;
        }
        Ok(())
    }
}
