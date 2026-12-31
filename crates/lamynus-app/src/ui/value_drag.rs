// SPDX-License-Identifier: LGPL-2.1-or-later
//! Blender-style value fields for the builder panels and the viewport handles.
//!
//! - Press on a value and drag left/right: the value changes continuously with the mouse. The
//!   pointer is hidden and wraps from one side of the window to the other, so a drag never
//!   stops at the screen edge; on release it comes back where the drag began.
//! - The change per pixel follows the value's size (0.01 mm steps near 3 mm, 1 mm steps near
//!   200 mm), so small and large values are both quick to set.
//! - Ctrl snaps to round increments, Shift moves ten times finer.
//! - Esc or a right click while dragging puts the value back as it was.
//! - A click without dragging (or a double click) types the value; Enter keeps it.

use eframe::egui::{self, Color32, CursorIcon, Event, Id, Key, PointerButton, Pos2, RawInput, Sense, Vec2, ViewportCommand};

#[derive(Clone, Copy, Debug)]
struct Active {
    owner: Id,
    start: f64,
    acc: f64,
    origin: Pos2,
    /// The pointer was moved by a wrap: its next jump is not a drag.
    skip: bool,
    cancel: bool,
}

fn key() -> Id {
    Id::new("lamynus-value-drag")
}

/// True while a value is being dragged (other Esc / right-click handlers stay quiet).
pub fn dragging(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Active>(key()).is_some())
}

/// Called on the raw input before any widget sees it: while a value drag runs, Esc and a
/// right click only revert that value.
pub fn filter_raw(ctx: &egui::Context, raw: &mut RawInput) {
    if !dragging(ctx) {
        return;
    }
    let mut cancel = false;
    raw.events.retain(|e| match e {
        Event::Key { key: Key::Escape, .. } => {
            cancel = true;
            false
        }
        Event::PointerButton { button: PointerButton::Secondary, .. } => {
            cancel = true;
            false
        }
        _ => true,
    });
    if cancel {
        ctx.data_mut(|d| {
            if let Some(mut a) = d.get_temp::<Active>(key()) {
                a.cancel = true;
                d.insert_temp(key(), a);
            }
        });
    }
}

/// The change per pixel of drag for a value that starts at `start`.
pub fn speed(start: f64, step: f64, int: bool) -> f64 {
    if int {
        return 0.05;
    }
    (0.004 * start.abs().max(step * 50.0)).max(step / 4.0)
}

/// A round increment near `speed × 40` (what Ctrl snaps to).
pub fn snap_increment(speed: f64, step: f64, int: bool) -> f64 {
    if int {
        return 1.0;
    }
    let raw = (speed * 40.0).max(step);
    10f64.powf(raw.log10().floor()).max(step)
}

/// What the value becomes after `acc` pixels of drag.
pub fn dragged_value(start: f64, acc: f64, lo: f64, hi: f64, step: f64, int: bool, fine: bool, snap: bool) -> f64 {
    let sp = speed(start, step, int) * if fine { 0.1 } else { 1.0 };
    let mut v = start + acc * sp;
    if snap {
        let inc = snap_increment(sp, step, int);
        v = (v / inc).round() * inc;
    }
    if int {
        v = v.round();
    } else {
        v = (v * 1e6).round() / 1e6;
    }
    v.clamp(lo, hi)
}

/// A value field: drag it Blender's way, or click to type. Returns the new value when it
/// changed (every frame of a drag, so the preview follows).
#[allow(clippy::too_many_arguments)]
pub fn value_field(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    value: f64,
    lo: f64,
    hi: f64,
    step: f64,
    int: bool,
    decimals: usize,
    suffix: &str,
    width: f32,
) -> Option<f64> {
    let id = ui.make_persistent_id(id_salt);
    let edit_id = id.with("edit");
    let ctx = ui.ctx().clone();
    // Typing.
    if let Some(mut text) = ctx.data(|d| d.get_temp::<String>(edit_id)) {
        let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(width).id(edit_id.with("te")));
        if !r.has_focus() && !r.lost_focus() {
            r.request_focus();
        }
        let done = r.lost_focus();
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        if done {
            ctx.data_mut(|d| d.remove::<String>(edit_id));
            let typed = text.trim().trim_end_matches(suffix.trim()).trim().replace(',', ".");
            if let Ok(v) = typed.parse::<f64>()
                && (enter || !ui.input(|i| i.key_pressed(Key::Escape)))
            {
                let v = if int { v.round() } else { v }.clamp(lo, hi);
                return (v != value).then_some(v);
            }
            return None;
        }
        ctx.data_mut(|d| d.insert_temp(edit_id, text));
        return None;
    }
    let shown = if int { format!("{}{suffix}", value.round() as i64) } else { format!("{value:.decimals$}{suffix}") };
    let h = ui.spacing().interact_size.y;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click_and_drag());
    let active = ctx.data(|d| d.get_temp::<Active>(key())).filter(|a| a.owner == id);
    let visuals = ui.style().interact(&resp);
    let fill = if active.is_some() { Color32::from_rgb(60, 90, 140) } else { visuals.bg_fill };
    ui.painter().rect_filled(rect, 3.0, fill);
    ui.painter().rect_stroke(rect, 3.0, visuals.bg_stroke, egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, &shown, egui::TextStyle::Button.resolve(ui.style()), visuals.text_color());
    if resp.hovered() && active.is_none() {
        ctx.set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    let resp = resp.on_hover_text("Drag: change (Ctrl: round steps, Shift: fine, Esc: undo) · Click: type a value");
    if resp.clicked() || resp.double_clicked() {
        ctx.data_mut(|d| d.insert_temp(edit_id, if int { format!("{}", value.round() as i64) } else { format!("{value:.decimals$}") }));
        return None;
    }
    if resp.drag_started() && active.is_none() {
        let origin = resp.interact_pointer_pos().unwrap_or(rect.center());
        ctx.data_mut(|d| d.insert_temp(key(), Active { owner: id, start: value, acc: 0.0, origin, skip: false, cancel: false }));
        return None;
    }
    let Some(mut a) = active else { return None };
    let end = |ctx: &egui::Context, origin: Pos2| {
        ctx.data_mut(|d| d.remove::<Active>(key()));
        ctx.send_viewport_cmd(ViewportCommand::CursorPosition(origin));
    };
    if a.cancel {
        end(&ctx, a.origin);
        return (a.start != value).then_some(a.start);
    }
    if !resp.dragged() {
        end(&ctx, a.origin);
        return None;
    }
    ctx.set_cursor_icon(CursorIcon::None);
    // Raw mouse motion keeps coming at the screen edge; without it, the pointer's own moves.
    let (raw_dx, has_raw, delta, pos, fine, snap) = ui.input(|i| {
        let mut dx = 0.0f32;
        let mut any = false;
        for e in &i.raw.events {
            if let Event::MouseMoved(d) = e {
                dx += d.x;
                any = true;
            }
        }
        (dx, any, i.pointer.delta(), i.pointer.hover_pos(), i.modifiers.shift, i.modifiers.command || i.modifiers.ctrl)
    });
    let dx = if has_raw {
        raw_dx as f64
    } else if a.skip {
        0.0
    } else {
        delta.x as f64
    };
    a.skip = false;
    a.acc += dx;
    // Wrap the pointer at the window's sides.
    if let Some(p) = pos {
        let screen = ctx.content_rect();
        let m = 6.0;
        let to = if p.x < screen.left() + m {
            Some(Pos2::new(screen.right() - 3.0 * m, p.y))
        } else if p.x > screen.right() - m {
            Some(Pos2::new(screen.left() + 3.0 * m, p.y))
        } else {
            None
        };
        if let Some(to) = to {
            ctx.send_viewport_cmd(ViewportCommand::CursorPosition(to));
            a.skip = true;
        }
    }
    ctx.data_mut(|d| d.insert_temp(key(), a));
    ctx.request_repaint();
    let v = dragged_value(a.start, a.acc, lo, hi, step, int, fine, snap);
    (v != value).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_follows_the_size_of_the_value() {
        // Small lengths move in hundredths, large ones in millimetres.
        assert!(speed(3.0, 0.01, false) < 0.02);
        assert!(speed(300.0, 0.1, false) > 1.0);
        assert_eq!(speed(5.0, 1.0, true), 0.05);
    }

    #[test]
    fn ctrl_snaps_to_round_steps_and_shift_is_finer() {
        let v = dragged_value(3.0, 37.0, 0.0, 20.0, 0.01, false, false, true);
        assert!(((v * 10.0).round() - v * 10.0).abs() < 1e-9, "{v}");
        let coarse = dragged_value(3.0, 100.0, 0.0, 20.0, 0.01, false, false, false) - 3.0;
        let fine = dragged_value(3.0, 100.0, 0.0, 20.0, 0.01, false, true, false) - 3.0;
        assert!((coarse / fine - 10.0).abs() < 0.2, "{coarse} {fine}");
        assert_eq!(dragged_value(3.0, -1e6, 0.5, 20.0, 0.01, false, false, false), 0.5);
        assert_eq!(dragged_value(4.0, 45.0, 0.0, 16.0, 1.0, true, false, false), 6.0);
    }
}
