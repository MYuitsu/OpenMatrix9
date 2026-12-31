// SPDX-License-Identifier: LGPL-2.1-or-later
//! AutoCheckMenu: runs every command of the Builder menu and of TSClay, one after the other,
//! each in its own scratch document (the user's document is never touched), and reports
//! whether it ran, what it made and how long each step took.
//!
//! A command is fed what it asks for: a curve when it works on a curve, a TSClay cage (with a
//! face, then an edge, then the whole cage picked) when it edits a cage, points when it asks
//! for points, Enter when it waits for one, and the panel's own values when it opens a panel.
use crate::addons::{FeatureName, SharedHost};
use crate::session::Controller;
use lamynus_core::{budget::Limits, model::Document};
use std::time::Instant;

/// What one command did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It ran and changed the document (or the selection, for selection tools).
    Pass,
    /// It started but stopped waiting for input the check cannot give.
    NeedsInput,
    /// It refused, failed or crashed.
    Fail,
}

#[derive(Debug, Clone)]
pub struct CheckRow {
    pub group: &'static str,
    pub code: String,
    pub outcome: Outcome,
    pub detail: String,
    pub start_ms: f64,
    pub preview_ms: f64,
    pub finish_ms: f64,
    pub new_objects: usize,
}

impl CheckRow {
    pub fn total_ms(&self) -> f64 {
        self.start_ms + self.preview_ms + self.finish_ms
    }
    /// Slower than a user would accept for one step (start, a preview, Enter).
    pub fn slow(&self) -> bool {
        self.start_ms.max(self.preview_ms).max(self.finish_ms) > 1500.0
    }
}

/// The Builder menu: Matrix 9's 16 builders and the two Matrix Gold additions.
pub const BUILDER_MENU: &[&str] = &[
    "BuilderEternity",
    "BuilderSignet",
    "TSClaySignetRing",
    "TSClayRing",
    "TextOnCurve",
    "BuilderRaised",
    "BuilderAwardRingBuilder",
    "Builder_Rope",
    "BuilderJump",
    "BuilderFreeFormKnot",
    "BuilderKnot",
    "BuilderPatternBuilder",
    "BuilderNautilusBuilder",
    "BuilderMillWork",
    "BuilderMillArea",
    "BuilderMillWorkC",
    "BuilderBailCreator",
    "BuilderGallery",
];

/// TSClay commands that are not checked: the Hub opens a panel only, and the axis picker is
/// part of the gumball.
const SKIP: &[&str] = &["TSClayHub", "TSClayGumballAxis", "AutoCheckMenu"];

/// TSClay commands that change a mode or a setting, not the model: running to the end is
/// their pass (Edit Item turns cage editing on, Set/Reset Plane move the TSClay working
/// plane, Selection Sets stores the selection).
const STATE_ONLY: &[&str] = &["TSClayEditItem", "TSClaySetPlane", "TSClayResetPlane", "TSClaySelectionSets"];

/// TSClay commands that build from a curve.
const FROM_CURVE: &[&str] = &["TSClayPipe", "TSClayRevolve", "TSClayFromCurve"];

/// TSClay commands that build from several curves: how many parallel curves they get.
const FROM_CURVES: &[(&str, usize)] = &[
    ("TSClayLoft", 3),
    ("TSClayFrom2Curves", 2),
    ("TSClaySweep1Rail", 2),
    ("TSClaySweep2Rails", 3),
];

/// TSClay commands that work on a cage and a curve together.
const CAGE_AND_CURVE: &[&str] = &["TSClayExtrudeAlongCurve", "TSClayMatch"];

/// TSClay commands that build a new cage with their own panel.
const PRIMITIVES: &[&str] = &[
    "TSClayBox",
    "TSClaySphere",
    "TSClayCylinder",
    "TSClayCone",
    "TSClayTorus",
    "TSClayPlane",
    "TSClayRing",
    "TSClaySignetRing",
];

/// Every command the check runs, with its menu: the Builder menu, then each TSClay command
/// the installed add-ons provide.
pub fn menu_codes(host: &SharedHost) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = BUILDER_MENU.iter().map(|c| ("Builder", (*c).to_owned())).collect();
    let mut tsclay: Vec<String> = host
        .lock()
        .map(|h| h.bound_commands().into_iter().map(|(code, _, _)| code).collect())
        .unwrap_or_default();
    tsclay.retain(|c| c.starts_with("TSClay") && !SKIP.contains(&c.as_str()));
    tsclay.sort();
    tsclay.dedup();
    out.extend(tsclay.into_iter().map(|c| ("TSClay", c)));
    out
}

fn polyline(points: &[[f64; 3]]) -> Vec<[f64; 3]> {
    points.to_vec()
}

/// The curve a curve-based command gets: the shape its own test uses.
fn curve_for(code: &str) -> Option<Vec<[f64; 3]>> {
    let tau = std::f64::consts::TAU;
    let pts: Vec<[f64; 3]> = match code {
        "TextOnCurve" | "Builder_Rope" | "BuilderMillWork" | "BuilderMillWorkC" => (0..12).map(|i| [i as f64 * 3.0 - 18.0, 4.0 * (i as f64 * 0.6).sin(), 0.0]).collect(),
        "BuilderFreeFormKnot" => (0..=64).map(|i| { let t = 0.3 + i as f64 / 64.0 * tau; [24.0 * t.sin(), 16.0 * (2.0 * t).sin(), 0.0] }).collect(),
        "BuilderNautilusBuilder" | "BuilderPatternBuilder" => (0..=24).map(|i| { let t = i as f64 / 24.0 * tau; [t.cos(), t.sin(), 0.0] }).collect(),
        "BuilderGallery" => (0..=48).map(|i| { let t = i as f64 / 48.0 * tau; [5.0 * t.cos(), 3.5 * t.sin(), 0.0] }).collect(),
        c if FROM_CURVE.contains(&c) => (0..8).map(|i| [i as f64 * 3.0, 2.0 * (i as f64 * 0.8).sin(), 0.0]).collect(),
        _ => return None,
    };
    Some(polyline(&pts))
}

fn scratch(host: &SharedHost, names: &[FeatureName<'_>]) -> Result<Controller, String> {
    let mut c = Controller::new(Document::with_template_tolerance("AutoCheckMenu"), Limits::default()).map_err(|e| e.to_string())?;
    c.attach_addons(host.clone(), names);
    Ok(c)
}

fn draw_curve(c: &mut Controller, pts: &[[f64; 3]]) -> Result<(), String> {
    let before: std::collections::BTreeSet<_> = c.document().entities.keys().copied().collect();
    c.submit("Polyline").map_err(|e| e.to_string())?;
    for p in pts {
        if c.session_point(*p).is_err() {
            break;
        }
    }
    let _ = c.submit("");
    // The new curve (object ids are not in creation order).
    let id = *c.document().entities.keys().find(|k| !before.contains(k)).ok_or("no curve")?;
    c.select_objects(&[id]).map_err(|e| e.to_string())
}

/// A TSClay box cage (3 × 3 × 2) to edit; its id.
fn make_cage(c: &mut Controller) -> Result<lamynus_core::identity::ObjectId, String> {
    c.run_addon_command("TSClayBox").map_err(|e| e.to_string())?;
    c.accept_addon_builder().map_err(|e| e.to_string())?;
    if c.is_running() || c.addon_session().is_some() {
        c.cancel();
    }
    c.document()
        .entities
        .iter()
        .find(|(_, e)| lamynus_core::model::is_tspline_box_cage(e))
        .map(|(id, _)| *id)
        .ok_or_else(|| "no TSClay box".to_owned())
}

/// A TSClay plane cage (an open grid); its id.
fn make_plane(c: &mut Controller) -> Result<lamynus_core::identity::ObjectId, String> {
    let before: std::collections::BTreeSet<_> = c.document().entities.keys().copied().collect();
    c.run_addon_command("TSClayPlane").map_err(|e| e.to_string())?;
    c.accept_addon_builder().map_err(|e| e.to_string())?;
    if c.is_running() || c.addon_session().is_some() {
        c.cancel();
    }
    c.document().entities.keys().find(|k| !before.contains(k)).copied().ok_or_else(|| "no TSClay plane".to_owned())
}

/// Drives a started command to its end: the panel's Enter, points, Enter for a selection.
/// Returns (preview ms, finish ms, what stopped it if it did not finish).
fn drive(c: &mut Controller) -> (f64, f64, Option<String>) {
    use lamynus_addon_abi::session::Want;
    let mut preview_ms = 0.0;
    let mut finish_ms = 0.0;
    let points = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 8.0, 0.0], [0.0, 8.0, 0.0], [5.0, 4.0, 3.0], [2.0, 2.0, 0.0]];
    let mut used = 0;
    let mut last_prompt = String::new();
    let mut same = 0;
    for _ in 0..12 {
        if c.addon_session().is_some_and(|s| s.reply.state["awaiting_start"] == true)
            && let Err(e) = c.start_ring_preview() {
            return (preview_ms, finish_ms, Some(e.to_string()));
        }
        if let Some(b) = c.addon_builder() {
            // Preview time = what a value change costs (dragging a value): the first
            // dimension moved by one step, then the preview redrawn.
            let nudge = b.specs.iter().find_map(|spec| {
                // Zero is the automatic value for profile overrides. A 0.01 mm
                // override collapses the Jump Ring rail instead of testing its default.
                if !b.active(spec) { return None; }
                let v = b.values.get(&spec.key)?;
                match (&spec.kind, v) {
                    (lamynus_addons::settings::Kind::Float { max, step, .. }, lamynus_addons::settings::SettingValue::Float(x)) if *x != 0.0 => {
                        let st = step.unwrap_or(0.1);
                        let next = if max.is_some_and(|m| x + st > m) { x - st } else { x + st };
                        Some((spec.key.clone(), lamynus_addons::settings::SettingValue::Float(next)))
                    }
                    _ => None,
                }
            });
            let t = Instant::now();
            if preview_ms == 0.0 && let Some((key, value)) = nudge {
                if let Err(e) = c.set_builder_value(&key, value) {
                    return (preview_ms, finish_ms, Some(e.to_string()));
                }
            }
            if c.addon_builder().is_some_and(|b| b.code == "BuilderRaised") {
                for update in ["UpdateText", "UpdateRing"] {
                    if let Err(e) = c.submit(update) {
                        return (preview_ms, finish_ms, Some(e.to_string()));
                    }
                }
            }
            c.refresh_builder_preview();
            preview_ms += t.elapsed().as_secs_f64() * 1000.0;
            let error = c.addon_builder().and_then(|b| b.preview.error.clone());
            let t = Instant::now();
            let accepted = c.accept_addon_builder();
            finish_ms += t.elapsed().as_secs_f64() * 1000.0;
            if let Err(e) = accepted {
                return (preview_ms, finish_ms, Some(error.unwrap_or_else(|| e.to_string())));
            }
            continue;
        }
        if !c.is_running() && c.addon_session().is_none() {
            return (preview_ms, finish_ms, None);
        }
        let prompt = c.prompt_text();
        if prompt == last_prompt {
            same += 1;
            if same >= 2 {
                return (preview_ms, finish_ms, Some(format!("dừng ở: {}", prompt.trim())));
            }
        } else {
            same = 0;
            last_prompt = prompt;
        }
        let want = c.addon_session().map(|s| s.reply.want);
        let t = Instant::now();
        let step = match want {
            Some(Want::Point) if used < points.len() => {
                used += 1;
                c.session_point(points[used - 1])
            }
            _ => c.submit(""),
        };
        finish_ms += t.elapsed().as_secs_f64() * 1000.0;
        if let Err(e) = step {
            return (preview_ms, finish_ms, Some(e.to_string()));
        }
    }
    (preview_ms, finish_ms, Some(format!("chưa xong sau 12 bước: {}", c.prompt_text().trim())))
}

fn waiting_for_input(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    ["select ", "pick ", "chọn ", "bấm ", "nothing is selected", "needs two openings",
     "start of the axis", "no creases there", "không có cạnh sắc", "dừng ở:"]
        .iter().any(|word| lower.contains(word))
}

#[cfg(test)]
#[test]
fn geometry_refusal_is_not_a_selection_prompt() {
    assert!(!waiting_for_input("Jump Ring Builder: wire thickness is too large for the tightest ring bend"));
    assert!(waiting_for_input("I/O: SubD from Surface: nothing is selected"));
}

/// One attempt at a command in a fresh scratch document prepared by `prepare`.
fn attempt(
    host: &SharedHost,
    names: &[FeatureName<'_>],
    group: &'static str,
    code: &str,
    prepare: &dyn Fn(&mut Controller) -> Result<(), String>,
) -> CheckRow {
    let mut row = CheckRow {
        group,
        code: code.to_owned(),
        outcome: Outcome::Fail,
        detail: String::new(),
        start_ms: 0.0,
        preview_ms: 0.0,
        finish_ms: 0.0,
        new_objects: 0,
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(CheckRow, Controller), String> {
        let mut c = scratch(host, names)?;
        prepare(&mut c)?;
        let before = c.document().clone();
        let before_parts = c.subselection().len();
        let before_rev = c.sub_revision();
        let mut row = row.clone();
        let t = Instant::now();
        let started = c.submit(code);
        row.start_ms = t.elapsed().as_secs_f64() * 1000.0;
        if let Err(e) = started {
            row.detail = e.to_string();
            // A refusal that asks for a pick is a command waiting for input, not a fault.
            if waiting_for_input(&row.detail) {
                row.outcome = Outcome::NeedsInput;
            }
            return Ok((row, c));
        }
        let (preview, finish, stopped) = drive(&mut c);
        row.preview_ms = preview;
        row.finish_ms = finish;
        row.new_objects = c.document().entities.keys().filter(|id| !before.entities.contains_key(id)).count();
        let changed = c.document() != &before;
        let picked = c.sub_revision() != before_rev || c.subselection().len() != before_parts;
        match stopped {
            None if changed || picked => {
                row.outcome = Outcome::Pass;
                row.detail = if row.new_objects > 0 { format!("tạo {} vật", row.new_objects) } else if changed { "đã sửa vật".into() } else { "đã đổi vùng chọn".into() };
            }
            None if STATE_ONLY.contains(&code) => {
                // These set a mode, a plane or a saved selection: nothing in the model changes.
                row.outcome = Outcome::Pass;
                row.detail = "chạy xong (lệnh đặt chế độ / mặt phẳng / bộ chọn, không đổi vật)".into();
            }
            None => {
                row.outcome = Outcome::NeedsInput;
                row.detail = "chạy xong nhưng không thay đổi gì".into();
            }
            Some(why) => {
                // Never count a refused or partially committed operation as successful.
                row.outcome = if !changed && waiting_for_input(&why) {
                    Outcome::NeedsInput
                } else {
                    Outcome::Fail
                };
                row.detail = why;
            }
        }
        if c.is_running() || c.addon_session().is_some() {
            c.cancel();
        }
        Ok((row, c))
    }));
    match result {
        Ok(Ok((r, _))) => r,
        Ok(Err(e)) => {
            row.detail = format!("không chuẩn bị được: {e}");
            row
        }
        Err(panic) => {
            row.detail = format!(
                "sập (panic): {}",
                panic.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| panic.downcast_ref::<String>().cloned()).unwrap_or_default()
            );
            row
        }
    }
}

/// Runs one command with the inputs it may need; cage edits try a face, an edge, then the
/// whole cage, and keep the first attempt that passes.
pub fn check_command(host: &SharedHost, names: &[FeatureName<'_>], group: &'static str, code: &str) -> CheckRow {
    if let Some(&(_, n)) = FROM_CURVES.iter().find(|(c, _)| *c == code) {
        return attempt(host, names, group, code, &move |c| {
            let mut ids = Vec::new();
            for k in 0..n {
                // Sweeps: the first curve is the rail along X, the last a profile across it.
                let pts: Vec<[f64; 3]> = if code.starts_with("TSClaySweep") && k == n - 1 {
                    (0..7).map(|i| { let t = i as f64 / 6.0 * std::f64::consts::PI; [0.0, 2.0 * t.cos(), 2.0 * t.sin()] }).collect()
                } else {
                    (0..8).map(|i| [i as f64 * 3.0, k as f64 * 5.0 + 0.6 * (i as f64).sin(), k as f64 * 1.5]).collect()
                };
                draw_curve(c, &pts)?;
                ids.extend(c.selected().iter().copied());
            }
            c.select_objects(&ids).map_err(|e| e.to_string())
        });
    }
    if code == "TSClayRemoveCreases" {
        return attempt(host, names, group, code, &|c| {
            let id = make_cage(c)?;
            let lamynus_core::geometry::Geometry::Mesh(mesh) = &c.document().entities[&id].geometry else {
                return Err("missing cage".into());
            };
            let [a, b] = [mesh.faces[0][0], mesh.faces[0][1]];
            c.select_objects(&[id]).map_err(|e| e.to_string())?;
            c.select_subobject(id, Subelement::MeshEdge { a: a.min(b), b: a.max(b) }).map_err(|e| e.to_string())?;
            c.submit("TSClayCrease").map_err(|e| e.to_string())?;
            c.refresh_addon_session();
            Ok(())
        });
    }
    if matches!(code, "TSClayFromMesh" | "TSClayFromTSplines" | "TSClayWrap") {
        return attempt(host, names, group, code, &|c| {
            let id = make_cage(c)?;
            let mut ids = vec![id];
            if code == "TSClayWrap" {
                c.select_objects(&[]).map_err(|e| e.to_string())?;
                ids.push(make_plane(c)?);
            }
            c.select_objects(&ids).map_err(|e| e.to_string())
        });
    }
    if code == "TSClayFromSurface" {
        return attempt(host, names, group, code, &|c| {
            let id = make_plane(c)?;
            c.select_objects(&[id]).map_err(|e| e.to_string())?;
            c.submit("TSClayToNurbs").map_err(|e| e.to_string())?;
            if let Some(reason) = drive(c).2 { return Err(reason); }
            let surface = c.document().entities.iter().find_map(|(id, entity)| {
                matches!(entity.geometry, lamynus_core::geometry::Geometry::Surface(_)).then_some(*id)
            }).ok_or("TSClayToNurbs did not create a surface")?;
            c.select_objects(&[surface]).map_err(|e| e.to_string())
        });
    }
    if CAGE_AND_CURVE.contains(&code) {
        return attempt(host, names, group, code, &|c| {
            // Match fits an open border to the curve: a TSClay plane has one.
            let id = if code == "TSClayMatch" { make_plane(c)? } else { make_cage(c)? };
            draw_curve(c, &[[0.0, 0.0, 3.0], [4.0, 1.0, 6.0], [8.0, -1.0, 9.0], [12.0, 0.0, 12.0]])?;
            let curve = *c.selected().first().ok_or("curve")?;
            c.select_objects(&[id, curve]).map_err(|e| e.to_string())?;
            if code == "TSClayExtrudeAlongCurve" {
                c.toggle_subobject(id, lamynus_scene::scene::Subelement::MeshFace(0)).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
    }
    if matches!(code, "TSClayRebuild" | "TSClayToNurbs") {
        // Both work on a cage that is one open grid: a TSClay plane.
        return attempt(host, names, group, code, &|c| {
            let id = make_plane(c)?;
            c.select_objects(&[id]).map_err(|e| e.to_string())
        });
    }
    if let Some(pts) = curve_for(code) {
        return attempt(host, names, group, code, &move |c| draw_curve(c, &pts));
    }
    if group == "Builder" || PRIMITIVES.contains(&code) {
        return attempt(host, names, group, code, &|_| Ok(()));
    }
    use lamynus_scene::scene::Subelement;
    let picks: [(&str, fn(&lamynus_core::geometry::Mesh) -> Option<Subelement>); 3] = [
        ("mặt", |m| (!m.faces.is_empty()).then_some(Subelement::MeshFace(0))),
        ("cạnh", |m| m.faces.first().map(|f| Subelement::MeshEdge { a: f[0].min(f[1]), b: f[0].max(f[1]) })),
        ("cả lồng", |_| None),
    ];
    let mut first: Option<CheckRow> = None;
    for (label, pick) in picks {
        let mut row = attempt(host, names, group, code, &|c| {
            let id = make_cage(c)?;
            c.select_objects(&[id]).map_err(|e| e.to_string())?;
            let lamynus_core::geometry::Geometry::Mesh(mesh) = &c.document().entities[&id].geometry else {
                return Err("cage".into());
            };
            if let Some(part) = pick(mesh) {
                c.toggle_subobject(id, part).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        if row.outcome == Outcome::Pass {
            row.detail = format!("{} (chọn {label})", row.detail);
            return row;
        }
        if first.is_none() {
            first = Some(row);
        }
    }
    first.expect("three attempts")
}

/// Runs the whole check.
pub fn run(host: &SharedHost, names: &[FeatureName<'_>], progress: impl FnMut(usize, usize, &str)) -> Vec<CheckRow> {
    run_until(host, names, progress, &std::sync::atomic::AtomicBool::new(false))
}

/// [`run`], stopping before the next command once `stop` is set (the window's Cancel).
pub fn run_until(
    host: &SharedHost,
    names: &[FeatureName<'_>],
    mut progress: impl FnMut(usize, usize, &str),
    stop: &std::sync::atomic::AtomicBool,
) -> Vec<CheckRow> {
    let mut codes = menu_codes(host);
    // LAMYNUS_AUTOCHECK_ONLY=TSClayPipe,BuilderKnot: just those.
    if let Ok(only) = std::env::var("LAMYNUS_AUTOCHECK_ONLY") {
        let only: Vec<&str> = only.split(',').map(str::trim).collect();
        codes.retain(|(_, c)| only.contains(&c.as_str()));
    }
    let total = codes.len();
    let mut rows = Vec::with_capacity(total);
    for (i, (group, code)) in codes.iter().enumerate() {
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            break;
        }
        progress(i, total, code);
        rows.push(check_command(host, names, group, code));
    }
    progress(rows.len(), total, "");
    rows
}

/// The report as a Markdown table, in Vietnamese.
pub fn report_markdown(rows: &[CheckRow]) -> String {
    let pass = rows.iter().filter(|r| r.outcome == Outcome::Pass).count();
    let needs = rows.iter().filter(|r| r.outcome == Outcome::NeedsInput).count();
    let fail = rows.iter().filter(|r| r.outcome == Outcome::Fail).count();
    let slow = rows.iter().filter(|r| r.slow()).count();
    let mut out = format!(
        "# AutoCheckMenu – Lamynus {}\n\n{} lệnh: {pass} đạt, {needs} cần thêm thao tác, {fail} lỗi, {slow} chậm (> 1,5 s một bước).\n\n| # | Menu | Lệnh | Kết quả | Khởi động ms | Preview ms | Enter ms | Ghi chú |\n|---|---|---|---|---:|---:|---:|---|\n",
        env!("CARGO_PKG_VERSION"),
        rows.len()
    );
    for (i, r) in rows.iter().enumerate() {
        let outcome = match (&r.outcome, r.slow()) {
            (Outcome::Pass, false) => "Đạt",
            (Outcome::Pass, true) => "Đạt (chậm)",
            (Outcome::NeedsInput, _) => "Cần thêm thao tác",
            (Outcome::Fail, _) => "LỖI",
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {:.0} | {:.0} | {:.0} | {} |\n",
            i + 1,
            r.group,
            r.code,
            outcome,
            r.start_ms,
            r.preview_ms,
            r.finish_ms,
            r.detail.replace('|', "/").replace('\n', " ")
        ));
    }
    out
}
