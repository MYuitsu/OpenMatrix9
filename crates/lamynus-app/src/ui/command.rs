// SPDX-License-Identifier: LGPL-2.1-or-later
//! One protected text document and one native editor state. The live row is a
//! pinned projection of that same document, never a second editable text buffer.
use super::*;
use crate::command_options::CommandOptionInterface;
use std::sync::Arc;

// Sampled from the user's 2026-10-20 green/gold reference.
pub(super) const COMMAND_BG: Color32 = Color32::from_rgb(1, 57, 28);
const COMMAND_INPUT_BG: Color32 = Color32::from_rgb(0, 81, 38);
const COMMAND_GOLD: Color32 = Color32::from_rgb(253, 216, 128);
const COMMAND_SELECTION: Color32 = Color32::from_rgb(24, 108, 65);

// Each wrapped row has its own hit area. A single bounding box would also
// capture neighbouring options on the first and last rows.
fn option_spans(
    galley: &egui::Galley,
    range: std::ops::Range<usize>,
) -> impl Iterator<Item = Rect> + '_ {
    let mut offset = 0;
    galley.rows.iter().filter_map(move |row| {
        let start = range.start.saturating_sub(offset);
        let end = range.end.saturating_sub(offset).min(row.glyphs.len());
        offset += row.char_count_including_newline().0;
        (start < end).then(|| {
            let mut rect = row.rect();
            rect.min.x += row.x_offset(CharIndex(start));
            rect.max.x = row.pos.x + row.x_offset(CharIndex(end));
            rect
        })
    })
}

#[test]
fn wrapped_option_spans_keep_both_rows_and_exclude_neighbours() {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        let font = egui::FontId::monospace(12.);
        let text = "Ø Sizes=16.51, 18.13 Next";
        let width = ui.fonts_mut(|f| f.layout_no_wrap("Ø Sizes=16.51, ".into(), font.clone(), Color32::WHITE)).size().x;
        let galley = ui.fonts_mut(|f| f.layout(text.into(), font, Color32::WHITE, width + 1.));
        let parts: Vec<_> = option_spans(&galley, 2..20).collect();
        assert_eq!(parts.len(), 2);
        assert!(parts[0].left() > 0. && parts[0].bottom() <= parts[1].top() + 0.5);
        assert_eq!(parts[1].left(), 0.);
        assert!(parts[1].right() < galley.rows[1].rect().right());
    });
    output.textures_delta.clear();
}

fn apply_command_theme(ui: &mut egui::Ui, paint: appearance::Paint) {
    let ink = paint.ink(COMMAND_GOLD);
    let background = paint.bg(COMMAND_BG);
    let tile = paint.tone(COMMAND_INPUT_BG, 0.07);
    let selected = paint.tone(COMMAND_SELECTION, 0.22);
    let visuals = ui.visuals_mut();
    visuals.override_text_color = Some(ink);
    visuals.panel_fill = background;
    visuals.extreme_bg_color = background;
    visuals.faint_bg_color = tile;
    visuals.selection.bg_fill = selected;
    visuals.selection.stroke = Stroke::new(1., ink);
    visuals.text_cursor.stroke = Stroke::new(1., ink);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = tile;
        widget.weak_bg_fill = tile;
        widget.fg_stroke = Stroke::new(1., ink);
        widget.bg_stroke = Stroke::new(1., selected);
    }
    visuals.widgets.hovered.bg_fill = selected;
    visuals.widgets.hovered.weak_bg_fill = selected;
    paint.apply(ui);
}

// Add-on values share the command frame. Keep the first button at its
// left edge and wrap upwards, leaving the editable line below untouched.
fn command_button_rows(
    ctx: &egui::Context,
    paint: appearance::Paint,
    key: &'static str,
    bounds: Rect,
    contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Area::new(egui::Id::new(key))
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(bounds.left_bottom())
        .default_width(bounds.width())
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            apply_command_theme(ui, paint);
            ui.set_width(bounds.width());
            ui.spacing_mut().item_spacing = Vec2::new(3., 1.);
            egui::Frame::new().fill(paint.bg(COMMAND_BG)).show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("command-button-rows")
                    .max_height(bounds.height())
                    .min_scrolled_height(1.)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(contents);
                    });
            });
        });
}

struct PromptOption {
    label: String,
    name: String,
    shortcut: Option<char>,
    native: Option<crate::command_options::CommandOptionId>,
}

impl MatrixApp {
    fn prompt_options(&self) -> (Vec<PromptOption>, bool) {
        let tools = self.controller.tools_input_options();
        let use_signature = !tools.is_empty() || self.controller.drawing_session_id().is_some();
        let options: Vec<PromptOption> = if self.between.is_some()
            || (self.surface_constraint.is_some() && self.has_nested_point_prompt())
            || self.elevator.is_some()
        {
            Vec::new()
        } else if !tools.is_empty() {
            tools.into_iter().map(|o| PromptOption {
                name: o.name, label: o.label, shortcut: o.shortcut, native: None,
            }).collect()
        } else if self.controller.drawing_session_id().is_some() {
            self.controller.drawing_options().into_iter().map(|(name, label, shortcut)| {
                PromptOption { label, name, shortcut, native: None }
            }).collect()
        } else {
            self.controller.command_options().into_iter().map(|o| PromptOption {
                name: o.id.name().to_owned(), label: o.label, shortcut: o.shortcut, native: Some(o.id),
            }).collect()
        };
        (options, use_signature)
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_inline_option_names(&self) -> Vec<String> {
        self.prompt_options().0.into_iter().map(|o| o.name).collect()
    }

    #[cfg(feature = "test-fixtures")]
    pub fn test_extra_option_names(&self) -> Vec<String> {
        let inline = self.test_inline_option_names();
        self.cmd_token_rects.keys()
            .filter(|name| !inline.contains(name))
            .filter(|name| name.as_str() != "Accept" || self.controller.addon_session().is_some()
                || self.controller.addon_builder().is_none_or(|b| b.preview.count > 0))
            .cloned().collect()
    }

    pub(super) fn activate_tool_input_option(&mut self, name: &str, draft: bool) {
        if draft {
            self.transcript.set_draft(&format!("{name}="));
        } else {
            let result = self.controller.submit(name);
            self.feedback(result);
        }
        self.focus_cmd = true;
    }
    pub(super) fn command_history_shortcut(&mut self, ctx: &egui::Context) {
        if !self.viewport_menu_owns_frame {
            let shortcut = ctx.input_mut(|input| {
                let pressed = input.events.iter().any(|event| {
                    matches!(event, egui::Event::Key {
                        key: Key::F2, pressed: true, repeat: false, modifiers, ..
                    } if *modifiers == Modifiers::NONE)
                });
                pressed && input.consume_key(Modifiers::NONE, Key::F2)
            });
            if self.controller.take_command_history_request() || shortcut {
                self.command_history_open = !self.command_history_open;
            }
        }
    }

    pub(super) fn command_history_body(&mut self, ui: &mut egui::Ui) {
        let mut history = self.transcript.history();
                if self.viewport_menu_owns_frame {
                    ui.disable();
                }
                egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut history)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY));
                });
    }


}

pub(super) fn consume_command_shortcut(ctx: &egui::Context, shortcut: char) -> bool {
    let text = shortcut.to_string();
    ctx.input_mut(|input| {
        if input.events.iter().any(|event| {
            matches!(event, egui::Event::Paste(_) | egui::Event::Ime(_))
                || matches!(event, egui::Event::Text(value) if value.chars().count() != 1)
        }) {
            return false;
        }
        let pressed = input.events.iter().any(|event| {
            matches!(event,
            egui::Event::Key { key: pressed_key, pressed: true, modifiers, .. }
            if pressed_key.name().eq_ignore_ascii_case(&text) && !modifiers.ctrl && !modifiers.alt && !modifiers.command)
        });
        let hit = input.events.iter().any(|event| {
            matches!(event,
            egui::Event::Key { key: pressed_key, pressed: true, repeat: false, modifiers, .. }
            if pressed_key.name().eq_ignore_ascii_case(&text) && !modifiers.ctrl && !modifiers.alt && !modifiers.command)
        });
        if pressed {
            input.events.retain(|event| !matches!(event,
                egui::Event::Key { key: pressed_key, pressed: true, .. } if pressed_key.name().eq_ignore_ascii_case(&text))
                && !matches!(event, egui::Event::Text(value) if value.eq_ignore_ascii_case(&text)));
        }
        hit
    })
}
/// The most command names the suggestion list holds (it scrolls past [`SUGGESTION_ROWS`]).
const SUGGESTION_LIMIT: usize = 200;
/// Rows the suggestion list shows before it scrolls.
const SUGGESTION_ROWS: usize = 12;
impl MatrixApp {
    /// Available command names matching the typed prefix, prefix matches first. The
    /// features catalog is the same list the icons bind, so a suggestion is always a
    /// command this build can actually dispatch.
    pub(super) fn command_suggestions_for(&self, query: &str) -> Vec<String> {
        let query = query.trim().to_ascii_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let names: std::collections::BTreeSet<String> = self
            .features
            .iter()
            .filter(|feature| Controller::availability(&feature.id).is_ok()
                || matches!(lamynus_core::top11::Top11Action::from_feature(&feature.id),
                    Some(lamynus_core::top11::Top11Action::Move | lamynus_core::top11::Top11Action::Rotate | lamynus_core::top11::Top11Action::Mirror)))
            .filter_map(|feature| feature.command.clone())
            .chain(chrome::toolbar_palette("Sculpt").iter().filter(|_|self.can_open_sculpt()).map(|name|name.replace(' ', "")))
            .chain(crate::sculpt_catalog::enabled().filter(|_|self.can_open_sculpt()).map(|(name,_)|name.replace(' ', "")))
            .chain(sculpt::CREATE_COMMANDS.into_iter().filter(|_|self.can_open_sculpt()).map(|(name, _)| name.to_owned()))
            // Commands of enabled add-ons (TSClay…, Matrix names) are typed too.
            .chain(self.controller.addon_typeable_names().iter().cloned())
            // App commands with no icon.
            .chain(["AutoCheckMenu", "TSClayHub"].into_iter().map(str::to_owned))
            // The Builder menu's own command names (`BuilderRaised`, `TextOnCurve`) are typed
            // as they are, although they are menu codes too.
            .chain(crate::autocheck::BUILDER_MENU.iter()
                .filter(|code| self.controller.addon_code(code).is_some())
                .map(|code| (*code).to_owned()))
            .collect();
        let mut matches: Vec<(u8, String)> = names
            .into_iter()
            .filter_map(|name| {
                let lower = name.to_ascii_lowercase();
                let rank = if lower == query {
                    0
                } else if lower.starts_with(&query) {
                    1
                } else if lower.contains(&query) {
                    2
                } else {
                    return None;
                };
                Some((rank, name))
            })
            .collect();
        matches.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| left.1.len().cmp(&right.1.len()))
                .then_with(|| {
                    left.1
                        .to_ascii_lowercase()
                        .cmp(&right.1.to_ascii_lowercase())
                })
        });
        // Like Matrix's autocomplete: every command that starts with the typed letters is listed
        // (the list scrolls); names that only contain them follow when there are few.
        let prefixed = matches.iter().filter(|(rank, _)| *rank < 2).count();
        matches.truncate(prefixed.max(8).min(SUGGESTION_LIMIT));
        matches.into_iter().map(|(_, name)| name).collect()
    }

    fn accept_command_suggestion(&mut self, command: &str) {
        self.transcript.set_draft(&format!("{command} "));
        self.focus_cmd = true;
        self.cmd_suggestions.clear();
        self.cmd_suggestion_index = 0;
        self.cmd_suggestions_query.clear();
    }

    pub(super) fn command_ui(&mut self, ui: &mut egui::Ui) {
        let history = self.options.paint(Region::History);
        let input = self.options.paint(Region::Input);
        let input_ink = input.ink(COMMAND_GOLD);
        let history_ink = history.ink(COMMAND_GOLD);
        apply_command_theme(ui, history);
        // One prompt for every invocation path (typed, menu, toolbar, MCP). The
        // controller owns the current stage text and its inline option signature;
        // refreshing here means a command that started without a feedback call
        // still names its options inside the live row instead of a chip row.
        let ctx = ui.ctx().clone();
        let id = egui::Id::new("matrix-command-transcript");
        let prompt = self.live_command_prompt();
        if self.transcript.prompt() != prompt {
            self.transcript.set_prompt(&prompt);
            // Reposition an active caret as the prompt changes length.
            // A viewport pick can advance the prompt without activating CMD.
            self.focus_cmd |= ctx.memory(|memory| memory.has_focus(id));
        }
        let popup_open = self.viewport_menu_owns_frame || egui::Popup::is_any_open(&ctx);
        let focused = !popup_open && ctx.memory(|m| m.has_focus(id));
        // Enter can confirm an IME candidate. Egui keeps composition purpose
        // private, so track its public event lifecycle before consuming keys.
        // A commit and Enter in one frame must also wait for a later Enter.
        let was_composing = self.cmd_ime_composing;
        let ime_frame =
            focused && ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Ime(_))));
        if focused {
            ctx.input(|i| {
                for event in &i.events {
                    match event {
                        egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                            self.cmd_ime_composing = !text.is_empty()
                        }
                        egui::Event::Ime(egui::ImeEvent::Commit(_))
                        | egui::Event::WindowFocused(false) => self.cmd_ime_composing = false,
                        _ => {}
                    }
                }
            });
        } else {
            self.cmd_ime_composing = false;
        }
        let composing = was_composing || self.cmd_ime_composing || ime_frame;
        let draft = self.transcript.draft().to_owned();
        let query = draft.trim().to_owned();
        // An exact snap word is point input. A fuzzy command match must not replace it.
        let exact_snap = self.has_nested_point_prompt() && Self::one_shot_snap_kind(&query).is_some();
        // An add-on prompt consumes its own options (e.g. Direction).
        // Avoid searching and replacing them with unrelated command names.
        let suggestions_visible = focused
            && self.controller.addon_session().is_none()
            && self.between.is_none() && !(self.surface_constraint.is_some() && self.has_nested_point_prompt()) && self.elevator.is_none()
            && !popup_open
            && !composing
            && !query.is_empty()
            && !draft.ends_with(' ')
            && !query.chars().any(char::is_whitespace)
            && !exact_snap
            // A value typed at a prompt (`10`, `-2.5`, `3,4,0`, `<45`) is input, never a command
            // name: `10` must not complete to `F10`.
            && query.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '-' | '!' | '\''))
            && !(query.starts_with('-') && query[1..].chars().next().is_none_or(|c| !c.is_ascii_alphabetic()))
            && self.controller.command_options().is_empty();
        if suggestions_visible {
            if query != self.cmd_suggestions_query {
                self.cmd_suggestions_query = query.clone();
                self.cmd_suggestion_index = 0;
                self.cmd_suggestions = self.command_suggestions_for(&query);
            } else if self.cmd_suggestion_index >= self.cmd_suggestions.len() {
                self.cmd_suggestion_index = 0;
            }
        } else {
            self.cmd_suggestions.clear();
            self.cmd_suggestion_index = 0;
            self.cmd_suggestions_query.clear();
        }
        let suggestions_open = suggestions_visible && !self.cmd_suggestions.is_empty();
        // A fast final keystroke and Enter can arrive together. Let TextEdit
        // apply the character before submitting, even when CMD just took focus.
        let enter_after_edit = !popup_open && !composing && (focused || self.focus_cmd)
            && ctx.input_mut(|i| {
                i.events.iter().take_while(|e| !matches!(e, egui::Event::Key {
                    key: Key::Enter, pressed: true, ..
                })).any(|e| matches!(e, egui::Event::Text(s) if !s.is_empty()))
                    && i.consume_key(Modifiers::NONE, Key::Enter)
            });
        let enter = focused && !composing && !enter_after_edit
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if focused && !composing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp))
        {
            if suggestions_open {
                let count = self.cmd_suggestions.len();
                self.cmd_suggestion_index = (self.cmd_suggestion_index + count - 1) % count;
            } else {
                self.transcript.recall_up();
                self.focus_cmd = true;
            }
        }
        if focused
            && !composing
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown))
        {
            if suggestions_open {
                self.cmd_suggestion_index =
                    (self.cmd_suggestion_index + 1) % self.cmd_suggestions.len();
            } else {
                self.transcript.recall_down();
                self.focus_cmd = true;
            }
        }
        if suggestions_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
            let selected = self.cmd_suggestions[self.cmd_suggestion_index].clone();
            self.accept_command_suggestion(&selected);
        }
        // Delete removes the selection when the editor holds no draft. The
        // command line normally keeps focus, so the global viewport handler
        // cannot see this key first.
        if focused
            && !composing
            && self.transcript.draft().is_empty()
            && !self.controller.is_running()
            && !self.controller.selected().is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete))
        {
            let ids: Vec<_> = self.controller.selected().iter().copied().collect();
            let result = self.controller.delete_objects(&ids).map(|_| ());
            self.feedback(result);
        }
        let was_running = self.controller.is_running() || self.controller.addon_session().is_some();
        // One accelerator path for every owner: the declared snapshot decides
        // which letter is advertised; typed text never bypasses the resolver.
        if !composing && !enter_after_edit
            && self.between.is_none() && !(self.surface_constraint.is_some() && self.has_nested_point_prompt()) && self.elevator.is_none()
            && !popup_open
            && (focused || ctx.memory(|m| m.focused().is_none()))
            && self.transcript.draft().is_empty()
        {
            for option in self.controller.command_options() {
                if let Some(shortcut) = option.shortcut
                    && consume_command_shortcut(&ctx, shortcut)
                {
                    self.submit_command_option(option.id);
                    break;
                }
            }
            for option in self.controller.tools_input_options() {
                if let Some(key) = option.shortcut.filter(|&key| consume_command_shortcut(&ctx, key)) {
                    if self.tools_shortcuts.len() >= 16 { self.tools_shortcuts.remove(0); }
                    self.tools_shortcuts.push(key);
                    self.activate_tool_input_option(&option.name, option.draft);
                    break;
                }
            }
        }
        if !popup_open && !composing && !enter && !enter_after_edit && self.transcript.draft().is_empty()
            && (focused || ctx.memory(|m| m.focused().is_none()))
            && self.controller.addon_session().is_some_and(|s| s.code == lamynus_curve_tools::ANGLE_ISO
                && s.reply.want == lamynus_addon_abi::session::Want::Point)
        {
            for letter in ['A', 'D'] {
                if consume_command_shortcut(&ctx, letter) {
                    let result = self.controller.submit(&letter.to_string());
                    self.feedback(result);
                    break;
                }
            }
        }
        if enter {
            // Enter takes the highlighted suggestion only for a name that is not a command as
            // typed: a command the add-ons provide (`BuilderRaised`, `TextOnCurve`) runs as
            // typed, and while a command waits for input the typed text is its input (Tab
            // still takes a suggestion).
            let busy = self.controller.is_running()
                || self.controller.addon_session().is_some()
                || self.controller.addon_builder().is_some();
            if suggestions_open
                && !busy
                && !self.cmd_suggestions.iter().any(|name| name.eq_ignore_ascii_case(&query))
                && self.controller.addon_code(&query).is_none()
                && !self.controller.resolve_typed_command(&query)
                    .is_some_and(|id| Controller::availability(id).is_ok())
            {
                let selected = self.cmd_suggestions[self.cmd_suggestion_index].clone();
                self.accept_command_suggestion(&selected);
            }
            self.submit_draft();
        } else if !focused && !enter_after_edit
            && !popup_open
            && self.transcript.draft().is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space))
        {
            // Space repeats when the command line is idle, exactly like an empty Enter; while the editor has
            // focus Space is ordinary text and never repeats (LAMYNUS-L3-03-10-006).
            self.submit_draft();
        }
        if was_running && !self.controller.is_running() && self.controller.addon_session().is_none() {
            self.release_command_editor_focus(&ctx);
        }
        let focus_requested = self.focus_cmd && !popup_open;
        if focus_requested {
            ctx.memory_mut(|m| m.request_focus(id));
            let mut state = TextEdit::load_state(&ctx, id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(
                    self.transcript.text().chars().count(),
                ))));
            state.store(&ctx, id);
            self.focus_cmd = false;
        }

        let cut = focused && ctx.input(|input| input.events.contains(&egui::Event::Cut));
        if (focused || focus_requested)
            && self.transcript.draft().is_empty()
            && ctx.input(|input| input.events.iter().any(|event| {
                matches!(event, egui::Event::Text(_) | egui::Event::Paste(_))
            }))
            && let Some(mut state) = TextEdit::load_state(&ctx, id)
        {
            // Start draft edit history against the current protected transcript.
            state.clear_undoer();
            state.store(&ctx, id);
        }

        let history_font = egui::TextStyle::Monospace.resolve(ui.style());
        let font = input.font(ui, egui::FontId::monospace(history_font.size));
        let row_height = ui.fonts_mut(|f| f.row_height(&font)) + 2.;
        let area = ui.available_rect_before_wrap();
        // The prompt names every option inline, so an idle prompt may wrap to more
        // rows; a draft keeps the single pinned row and scrolls horizontally like
        // the Matrix command line. Measuring the prompt before the history area
        // lets the panel reserve the exact height in the same frame.
        let draft_empty = self.transcript.draft().is_empty();
        let prompt_wrap = if draft_empty {
            (area.width() - 2.).max(1.)
        } else {
            f32::INFINITY
        };
        let measured_height = if draft_empty {
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = prompt_wrap;
            job.append(
                self.transcript.prompt(),
                0.,
                egui::TextFormat {
                    font_id: font.clone(),
                    ..Default::default()
                },
            );
            ui.fonts_mut(|f| f.layout_job(job)).size().y + 2.
        } else {
            row_height
        };
        // Prefer a full prompt to a full history row. Short, user-sized
        // command frames may still need to scroll the idle prompt itself.
        let live_height = measured_height.clamp(row_height, (area.height() - 3.).max(row_height));
        let overflow = draft_empty && measured_height > live_height;
        let history_height = (area.height() - live_height - 2.).max(1.);
        // The editor keeps every character for selection, keyboard editing,
        // clipboard, and IME. Only its live row's glyphs are hidden here; that
        // row is painted below, outside the history scroll clipping rectangle.
        let mut layouter = |ui: &egui::Ui, buf: &dyn TextBuffer, _: f32| {
            // Input can retire old history at the byte limit. Resolve from the
            // current document on every layout, never a pre-edit byte offset.
            // History ends at a newline; the prompt/draft occupy one live row.
            let history_bytes = buf.as_str().rfind('\n').map_or(0, |i| i + 1);
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = f32::INFINITY;
            job.append(
                &buf.as_str()[..history_bytes],
                0.,
                egui::TextFormat {
                    font_id: history_font.clone(),
                    color: history_ink,
                    ..Default::default()
                },
            );
            job.append(
                &buf.as_str()[history_bytes..],
                0.,
                egui::TextFormat {
                    font_id: font.clone(),
                    color: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let scrolled = egui::ScrollArea::both()
            .id_salt("command-scroll")
            .animated(false)
            .auto_shrink([false, false])
            // egui otherwise expands a short history area to 64 points,
            // pushing add-on buttons over the live line on high-DPI screens.
            .min_scrolled_height(1.)
            .max_height(history_height)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                // Keep one editor for selection and IME, but only let visible
                // history rows determine the scroll extent. A long transparent
                // draft otherwise scrolls short history offscreen at high DPI.
                let mut editor = ui.new_child(egui::UiBuilder::new());
                let output = TextEdit::multiline(&mut self.transcript)
                    .interactive(!popup_open)
                    .id(id)
                    .font(font.clone())
                    .text_color(history_ink)
                    .frame(egui::Frame::new())
                    .desired_width(f32::INFINITY)
                    .desired_rows(1)
                    .return_key(None)
                    .layouter(&mut layouter)
                    .show(&mut editor);
                if let Some((_, rows)) = output.galley.rows.split_last() {
                    let width = rows.iter().map(|row| row.rect().right()).fold(0., f32::max);
                    let height = rows.last().map_or(0., |row| row.rect().bottom());
                    ui.set_min_size(Vec2::new(width, height));
                }
                output
            });
        // A command icon click can make TextEdit give up focus in the same frame
        // that the command opens a prompt. Honor the prompt's focus request.
        if focus_requested && (self.controller.is_running() || self.controller.addon_session().is_some()) {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        self.cmd_history_rect = Some(scrolled.inner_rect);
        let mut state = scrolled.inner.state;
        if cut && let Some(range) = state.cursor.char_range()
            && range.is_empty() && range.primary.index.0 < self.transcript.protected_chars()
        {
            // Ctrl+A/Cut can delete only the draft, while egui moves the caret to
            // the beginning of the copied text. Leave the caret in the draft.
            state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(
                self.transcript.protected_chars(),
            ))));
        }
        let full_galley = scrolled.inner.galley;
        let full_origin = scrolled.inner.galley_pos;
        let history_chars = self.transcript.history().chars().count();
        let live: String = self.transcript.text().chars().skip(history_chars).collect();
        let live_prompt = &live[..live.len() - self.transcript.draft().len()];
        let (options, use_signature) = self.prompt_options();
        // A token may also occur in the instruction (e.g. Distance).
        let signature = if use_signature {
            live_prompt.rfind(" ( ").map_or(0, |i| i + 3)
        } else { 0 };
        let mut search_from = signature;
        let inline_options = !options.is_empty()
            && options.iter().all(|option| {
                if let Some(at) = live_prompt[search_from..].find(option.label.as_str()) {
                    search_from += at + option.label.len();
                    true
                } else {
                    false
                }
            });
        let mut live_job = egui::text::LayoutJob::default();
        let mut offset = 0;
        for option in options.iter().filter(|_| inline_options) {
            let label = &option.label;
            let from = offset.max(signature);
            if let Some(relative) = live_prompt[from..].find(label.as_str()) {
                let byte = from + relative;
                live_job.append(
                    &live[offset..byte],
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: input_ink,
                        ..Default::default()
                    },
                );
                let underline = option
                    .shortcut
                    .and_then(|shortcut| {
                        label.char_indices().find_map(|(index, ch)| {
                            ch.eq_ignore_ascii_case(&shortcut).then_some(byte + index)
                        })
                    })
                    .unwrap_or(byte);
                if underline > byte {
                    live_job.append(
                        &live[byte..underline],
                        0.0,
                        egui::TextFormat {
                            font_id: font.clone(),
                            color: input_ink,
                            ..Default::default()
                        },
                    );
                }
                let next = if option.shortcut.is_none() && option.native.is_none() {
                    underline
                } else {
                    underline + live[underline..].chars().next().map_or(0, char::len_utf8)
                };
                live_job.append(
                    &live[underline..next],
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: input_ink,
                        underline: Stroke::new(1.0, input_ink),
                        ..Default::default()
                    },
                );
                live_job.append(
                    &live[next..byte + label.len()],
                    0.0,
                    egui::TextFormat {
                        font_id: font.clone(),
                        color: input_ink,
                        ..Default::default()
                    },
                );
                offset = byte + label.len();
            }
        }
        live_job.append(
            &live[offset..],
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: input_ink,
                ..Default::default()
            },
        );
        let gutter = if overflow { ui.spacing().scroll.bar_width + 4. } else { 0. };
        live_job.wrap.max_width = if self.transcript.draft().is_empty() {
            (area.width() - gutter - 2.).max(1.)
        } else {
            f32::INFINITY
        };
        let live_galley = ui.fonts_mut(|f| f.layout_job(live_job));
        let rect = Rect::from_min_size(
            egui::pos2(area.left(), area.bottom() - live_height),
            Vec2::new(area.width(), live_height),
        );
        // Keep glyphs, hit testing and caret on the same scrolled origin.
        // The option list is at the end, so open there. The wheel and the
        // scrollbar can still reveal the instructions at the start.
        let scroll_y = if overflow {
            let mut pane = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            egui::ScrollArea::vertical()
                .id_salt("command-long-prompt")
                .animated(false)
                .min_scrolled_height(1.)
                .max_height(rect.height())
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show_viewport(&mut pane, |ui, viewport| {
                    ui.set_min_height(live_galley.size().y + 2.);
                    viewport.min.y
                })
                .inner
        } else {
            0.
        };
        let rect = rect.with_max_x((rect.right() - gutter).max(rect.left()));
        self.cmd_rect = Some(rect);
        let response = ui.interact(
            rect,
            id.with("pinned-row"),
            if popup_open {
                Sense::hover()
            } else {
                Sense::click_and_drag()
            },
        );
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0, input.bg(COMMAND_INPUT_BG));
        painter.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1., input_ink.gamma_multiply(0.45)),
        );
        let mut origin = rect.min + Vec2::new(0., 1. - scroll_y);
        let focused = ctx.memory(|m| m.has_focus(id));
        if focused
            && let Some(range) = state.cursor.char_range()
            && range.primary.index.0 >= history_chars
        {
            let local = CCursor::new(range.primary.index.0 - history_chars);
            let x = live_galley.pos_from_cursor(local).left();
            if x < self.cmd_horizontal_offset {
                self.cmd_horizontal_offset = x;
            }
            if x > self.cmd_horizontal_offset + rect.width() - 4. {
                self.cmd_horizontal_offset = (x - rect.width() + 4.).max(0.);
            }
        }
        self.cmd_horizontal_offset = self
            .cmd_horizontal_offset
            .min((live_galley.size().x - rect.width() + 4.).max(0.));
        origin.x -= self.cmd_horizontal_offset;
        // Clickable underlined polyline option shortcuts drawn over the prompt.
        self.cmd_token_rects.clear();
        if inline_options && !popup_open && !composing && self.transcript.draft().is_empty() {
            let mut option_offset = signature;
            for option in &options {
                let label = &option.label;
                if let Some(relative) = live_prompt[option_offset..].find(label.as_str()) {
                    let byte = option_offset + relative;
                    option_offset = byte + label.len();
                    let chars = live[..byte].chars().count();
                    let mut clicked = false;
                    let mut exclusive = false;
                    let range = chars..chars + label.chars().count();
                    let token = id.with(("command-shortcut", option.native, &option.name, self.controller.drawing_session_id()));
                    for (part, span) in option_spans(&live_galley, range).enumerate() {
                        let hit = span.translate(origin.to_vec2()).intersect(rect);
                        if !hit.is_positive() { continue; }
                        self.cmd_token_rects.entry(option.name.clone()).or_insert(hit);
                        let response = ui.interact(hit, token.with(part), Sense::click());
                        clicked |= response.clicked();
                        exclusive |= response.secondary_clicked();
                    }
                    if exclusive && self.controller.set_point_axes().is_some()
                        && let Some(i) = ["SetX", "SetY", "SetZ"].iter().position(|&key| key == option.name)
                    {
                        let result = self.controller.set_point_axis(i, true);
                        self.feedback(result);
                        self.focus_cmd = true;
                    } else if clicked {
                        #[cfg(feature = "test-fixtures")]
                        ctx.data_mut(|d| d.insert_temp(egui::Id::new("test-clicked-option"), option.name.clone()));
                        if let Some(id) = option.native {
                            self.submit_command_option(id);
                        } else if let Some(tool) = self.controller.tools_input_options().into_iter().find(|o| o.name == option.name) {
                            self.activate_tool_input_option(&tool.name, tool.draft);
                        } else if let Some(s) = self.controller.addon_session()
                            && let Some(token) = s.reply.options.iter().find(|o| o.name == option.name)
                        {
                            if matches!(token.kind, lamynus_addon_abi::session::OptionKind::Number)
                                && !(s.code == lamynus_curve_tools::SOFT_EDIT && token.name == "Distance")
                            {
                                self.transcript.set_draft(&format!("{}=", token.name));
                            } else {
                                let result = self.controller.submit(&option.name);
                                self.feedback(result);
                            }
                            self.focus_cmd = true;
                        }
                    }
                }
            }
        }
        let history_drag = ui.is_being_dragged(id);
        let pointer = response.interact_pointer_pos().or_else(|| {
            if history_drag {
                ui.input(|i| i.pointer.interact_pos())
            } else {
                None
            }
        });
        if let Some(pos) = pointer {
            let cursor = if pos.y < rect.top() {
                full_galley.cursor_from_pos(pos - full_origin)
            } else {
                let local = live_galley.cursor_from_pos(pos - origin);
                CCursor::new(history_chars + local.index.0)
            };
            let dragged = ui.is_being_dragged(response.id) || (rect.contains(pos) && history_drag);
            if state
                .cursor
                .pointer_interaction(ui, &response, cursor, &full_galley, dragged)
            {
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
        if response.hovered() {
            ui.set_cursor_icon(egui::CursorIcon::Text);
        }
        if response.clicked() || response.dragged() {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if ctx.memory(|m| m.has_focus(id))
            && let Some(range) = state.cursor.char_range()
        {
            let selection = range.as_sorted_char_range();
            let start = selection.start.0.saturating_sub(history_chars);
            let end = selection.end.0.saturating_sub(history_chars);
            if start < end {
                let a = live_galley.pos_from_cursor(CCursor::new(start));
                let b = live_galley.pos_from_cursor(CCursor::new(end));
                painter.rect_filled(
                    Rect::from_min_max(
                        origin + Vec2::new(a.left(), a.top()),
                        origin + Vec2::new(b.left(), b.bottom()),
                    ),
                    0,
                    input.tone(COMMAND_SELECTION, 0.22),
                );
                if self.cmd_ime_composing {
                    painter.line_segment(
                        [
                            origin + Vec2::new(a.left(), b.bottom()),
                            origin + Vec2::new(b.left(), b.bottom()),
                        ],
                        Stroke::new(1., input_ink),
                    );
                }
            }
            if range.primary.index.0 >= history_chars {
                let caret = live_galley
                    .pos_from_cursor(CCursor::new(range.primary.index.0 - history_chars))
                    .translate(origin.to_vec2());
                painter.line_segment(
                    [caret.left_top(), caret.left_bottom()],
                    Stroke::new(1., input_ink),
                );
                // Native IME composition still belongs to the same TextEdit;
                // place its candidate window at the visible pinned caret.
                ui.output_mut(|o| {
                    if let Some(ime) = &mut o.ime {
                        ime.rect = rect;
                        ime.cursor_rect = caret;
                    }
                });
            }
        }
        painter.galley(origin, Arc::clone(&live_galley), input_ink);
        if suggestions_open && focused && !self.cmd_suggestions.is_empty() {
            let suggestions = self.cmd_suggestions.clone();
            let selected = self.cmd_suggestion_index.min(suggestions.len() - 1);
            let line = ui.fonts_mut(|f| f.row_height(&font)) + 6.;
            let height = line * suggestions.len().min(SUGGESTION_ROWS) as f32 + 8.;
            let content = ui.ctx().content_rect();
            // The list drops below the command row like the Matrix8 autocomplete; the
            // above-the-row fallback exists only when the row itself sits near the
            // bottom edge of the window.
            let below = rect.bottom() + 2.;
            let top = if below + height <= content.bottom() {
                below
            } else {
                (rect.top() - height).max(content.top())
            }
            .clamp(
                content.top(),
                (content.bottom() - height).max(content.top()),
            );
            let mut picked = None;
            let shown = egui::Area::new(id.with("command-suggestions"))
                .fixed_pos(egui::pos2(rect.left(), top))
                .order(egui::Order::Foreground)
                .show(&ctx, |ui| {
                    input.apply(ui);
                    egui::Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_min_width(rect.width().clamp(260., 420.));
                            egui::ScrollArea::vertical()
                                .max_height(line * SUGGESTION_ROWS as f32)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for (index, name) in suggestions.iter().enumerate() {
                                        let response = ui.selectable_label(index == selected, name);
                                        // Follow the arrow keys, but leave the wheel free.
                                        if index == selected && ui.data_mut(|d| {
                                            let last = d.get_temp_mut_or(id.with("suggestion-shown"), usize::MAX);
                                            std::mem::replace(last, selected) != selected
                                        }) {
                                            response.scroll_to_me(None);
                                        }
                                        if response.clicked() {
                                            picked = Some(name.clone());
                                        }
                                    }
                                });
                        });
                });
            self.cmd_suggestions_rect = Some(shown.response.rect);
            if let Some(name) = picked {
                self.accept_command_suggestion(&name);
            }
        } else {
            self.cmd_suggestions_rect = None;
        }
        // An interactive add-on command shows its sub-options: `Close=No  Length  Undo …`.
        // A click on a flag/choice/action sends it at once; a number puts `Length=` in the line.
        if !popup_open && !composing && let Some(mut axes) = self.controller.set_point_axes() {
            let mut selected = None;
            egui::Area::new(egui::Id::new("cmd-session-tokens"))
                .fixed_pos(egui::pos2(rect.left(), rect.top() - 22.))
                .order(egui::Order::Middle)
                .show(&ctx, |ui| {
                    apply_command_theme(ui, input);
                    ui.horizontal(|ui| {
                        for (i, name) in ["X", "Y", "Z"].iter().enumerate() {
                            let response = ui.checkbox(&mut axes[i], *name);
                            self.cmd_token_rects.insert(name.to_string(), response.rect);
                            if response.clicked() || response.secondary_clicked() {
                                selected = Some((i, response.secondary_clicked()));
                            }
                        }
                    });
                });
            if let Some((i, exclusive)) = selected {
                #[cfg(feature = "test-fixtures")]
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("test-clicked-option"), ["X", "Y", "Z"][i].to_owned()));
                let result = self.controller.set_point_axis(i, exclusive);
                self.feedback(result);
                self.focus_cmd = true;
            }
        } else if !popup_open
            && self.controller.drawing_session_id().is_none()
            && self.controller.tools_input_options().is_empty()
            && !self.controller.ring_rail_is_open()
            && self.controller.phase() == crate::session::CmdPhase::Idle
            && let Some(session) = self.controller.addon_session()
        {
            use lamynus_addon_abi::session::OptionKind;
            let mut options = session.reply.options.clone();
            let mut tokens = session.tokens(self.controller.tr());
            // A command with a builder panel also shows the panel values: `GirdleScale=105 …`.
            if let Some(b) = self
                .controller
                .addon_builder()
                .filter(|b| b.code == session.code)
            {
                for (key, label) in b.tokens_tr(self.controller.tr()) {
                    let spec = b.specs.iter().find(|s| s.key == key).expect("token spec");
                    let kind = match &spec.kind {
                        lamynus_addons::settings::Kind::Bool => OptionKind::Toggle,
                        lamynus_addons::settings::Kind::Enum { choices } => OptionKind::Choice {
                            choices: choices.clone(),
                        },
                        _ => OptionKind::Number,
                    };
                    options.push(lamynus_addon_abi::session::OptionToken {
                        name: spec.option.clone(),
                        value: None,
                        kind,
                    });
                    tokens.push((key, label));
                }
            }
            let mut clicked: Option<usize> = None;
            command_button_rows(&ctx, input, "cmd-session-tokens", scrolled.inner_rect, |ui| {
                for (i, (name, label)) in tokens.iter().enumerate() {
                    let response = ui.small_button(label);
                    self.cmd_token_rects.insert(name.clone(), response.rect);
                    if response.clicked() {
                        clicked = Some(i);
                    }
                }
            });
            if let Some(i) = clicked {
                #[cfg(feature = "test-fixtures")]
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("test-clicked-option"), tokens[i].0.clone()));
                let option = &options[i];
                match option.kind {
                    OptionKind::Number => {
                        self.transcript.set_draft(&format!("{}=", option.name));
                    }
                    _ => {
                        let result = self.controller.submit_effect(&option.name).map(|_| ());
                        self.feedback(result);
                    }
                }
                self.focus_cmd = true;
            }
        }
        // An open add-on builder shows its options the same way: `Size=1.5  Spacing=0.2 …`.
        // A click on a choice/flag steps it; a click on a number puts `Size=` in the line.
        if !popup_open
            && self.controller.phase() == crate::session::CmdPhase::Idle
            && self.controller.addon_session().is_none()
            && let Some(b) = self.controller.addon_builder()
        {
            let tokens = b.tokens();
            let steppable: std::collections::BTreeSet<String> = b
                .specs
                .iter()
                .filter(|s| {
                    matches!(
                        s.kind,
                        lamynus_addons::settings::Kind::Bool | lamynus_addons::settings::Kind::Enum { .. }
                    )
                })
                .map(|s| s.key.clone())
                .collect();
            let options: std::collections::BTreeMap<String, String> = b
                .specs
                .iter()
                .map(|s| (s.key.clone(), s.option.clone()))
                .collect();
            let can_accept = b.preview.count > 0;
            let mut clicked: Option<String> = None;
            let mut accept = false;
            command_button_rows(&ctx, input, "cmd-builder-tokens", scrolled.inner_rect, |ui| {
                for (key, label) in &tokens {
                    let response = ui.small_button(label);
                    self.cmd_token_rects.insert(key.clone(), response.rect);
                    if response.clicked() {
                        clicked = Some(key.clone());
                    }
                }
                let response =
                    ui.add_enabled(can_accept, egui::Button::new("Enter = Đặt").small());
                self.cmd_token_rects.insert("Accept".into(), response.rect);
                accept = response.clicked();
            });
            if let Some(key) = clicked {
                #[cfg(feature = "test-fixtures")]
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("test-clicked-option"), key.clone()));
                if steppable.contains(&key) {
                    if let Err(e) = self.controller.step_builder_value(&key) {
                        self.status.error(&e.to_string());
                    }
                } else if let Some(option) = options.get(&key) {
                    self.transcript.set_draft(&format!("{option}="));
                }
                self.focus_cmd = true;
            }
            if accept {
                #[cfg(feature = "test-fixtures")]
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("test-clicked-option"), String::from("Accept")));
                let result = self.controller.accept_addon_builder();
                self.feedback(result);
            }
        }
        state.store(&ctx, id);
        ui.allocate_rect(rect, Sense::hover());
        if enter_after_edit {
            self.submit_draft();
            if was_running && !self.command_prompt_active() {
                self.release_command_editor_focus(&ctx);
            }
            ctx.request_repaint();
        }
    }
}
