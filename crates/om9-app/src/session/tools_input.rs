// SPDX-License-Identifier: LGPL-2.1-or-later
//! Tools use the same live setting schema for CMD, accelerators and panel edits.
use super::Controller;
use om9_addons::settings::Kind;

pub(crate) struct ToolOption {
    pub name: String,
    pub label: String,
    pub shortcut: Option<char>,
    pub draft: bool,
}

impl Controller {
    pub(crate) fn tools_input_options(&self) -> Vec<ToolOption> {
        let Some(session) = self.addon_session() else { return vec![] };
        if !crate::menu_catalog::TOOLS.contains(&session.code.as_str()) || self.ring_rail_is_open() {
            return vec![];
        }
        let Some(builder) = self.addon_builder().filter(|b| b.code == session.code) else { return vec![] };
        let mut options: Vec<_> = session.reply.options.iter().map(|token| ToolOption {
            name: token.name.clone(), label: self.tr().token(&token.name, token.value.as_deref()),
            shortcut: None, draft: matches!(token.kind, om9_addon_abi::session::OptionKind::Number),
        }).collect();
        if session.code == "BuilderProfilePlacer" && session.reply.state["pp_detached"].is_string() {
            options.push(ToolOption { name: "BreakMirror".into(), label: self.tr().token("BreakMirror", None),
                shortcut: None, draft: false });
        }
        if session.code == "BuilderBooleanBuilder" && self.can_undo_boolean() {
            options.push(ToolOption { name: "UndoBoolean".into(), label: self.tr().token("UndoBoolean", None),
                shortcut: None, draft: false });
        }
        let live: std::collections::BTreeSet<_> = options.iter().map(|o| o.name.clone()).collect();
        options.extend(builder.tokens_tr(self.tr()).into_iter().filter_map(|(key, label)| {
            let spec = builder.specs.iter().find(|s| s.key == key)?;
            (builder.active(spec) && !builder.hidden(spec) && !live.contains(&spec.option)).then(|| ToolOption {
                name: spec.option.clone(), label, shortcut: None,
                draft: !matches!(spec.kind, Kind::Bool | Kind::Enum { .. }),
            })
        }));
        let mut used = std::collections::BTreeSet::new();
        // Reserve the actions even during picks, so a repeat cannot edit a setting.
        if session.code == "BuilderFourProfile" {
            for (name, key) in [("AddProfile", 'A'), ("SetPlane", 'L')] {
                used.insert(key);
                if let Some(action) = options.iter_mut().find(|o| o.name == name) {
                    action.shortcut = Some(key);
                }
            }
        }
        // The tension field disappears at G0. Keep L for continuity through
        // the entire cycle so the next keystroke never opens a numeric draft.
        if session.code == "Builder3dPrinting" && options.iter().any(|o| o.name == "BlendContinuity") {
            used.insert('B');
            for option in &mut options {
                option.shortcut = match option.name.as_str() {
                    "BlendContinuity" => Some('L'),
                    "BlendTension" => Some('B'),
                    _ => None,
                };
            }
            used.insert('L');
        }
        for option in options.iter_mut().filter(|o| o.shortcut.is_none()) {
            option.shortcut = option.name.chars().next().filter(char::is_ascii_alphabetic)
                .map(|c| c.to_ascii_uppercase()).filter(|c| used.insert(*c));
        }
        for option in options.iter_mut().filter(|o| o.shortcut.is_none()) {
            option.shortcut = option.name.chars().filter(char::is_ascii_alphabetic)
                .map(|c| c.to_ascii_uppercase()).find(|c| used.insert(*c));
        }
        // Free Place has no Count. Reuse C for Mirror and leave B available
        // for BreakMirror, which only appears once a pair exists.
        if session.code == "BuilderProfilePlacer"
            && let Some(mirror) = options.iter_mut().find(|o| o.name == "Mirror")
            && used.insert('C')
        {
            mirror.shortcut = Some('C');
        }
        // A short name may have no free letters left. Only
        // after allocating all mnemonics, use an explicit [key] for these.
        // Never take U from the step-back action.
        for option in options.iter_mut().filter(|o| o.shortcut.is_none()) {
            option.shortcut = ('A'..='Z').find(|&key| key != 'U' && used.insert(key));
        }
        for option in &mut options {
            if let Some(key) = option.shortcut
                && !option.label.split('=').next().unwrap_or_default()
                    .chars().any(|c| c.eq_ignore_ascii_case(&key)) {
                option.label = format!("[{key}]{}", option.label);
            }
        }
        options
    }

    /// Navigation tracks the exact session, even for Tools that are not drawings.
    pub(crate) fn pointer_input_session_id(&self) -> Option<uuid::Uuid> {
        self.addon_session().map(|s| s.prompt_token().0)
    }

    pub(crate) fn pointer_command_run(&self) -> Option<u64> {
        (self.ring_rail_is_open() || self.running_feature().is_some_and(|id|
            id.starts_with("OM9-CURVE-") || id.starts_with("OM9-SURFACE-") || id.starts_with("OM9-TOOLS-")))
            .then(|| self.command_run())
    }
}
