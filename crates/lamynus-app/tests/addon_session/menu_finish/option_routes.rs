// SPDX-License-Identifier: LGPL-2.1-or-later
//! Exercise each advertised token in isolation, including selected-source prompts.
//! Seed just the History entry here. The geometry tests exercise actual commits.
use super::*;

#[derive(Debug, PartialEq)]
struct State {
    prompt: String,
    draft: String,
    inline: Vec<String>,
    options: Vec<lamynus_addon_abi::session::OptionToken>,
    builder: Vec<(String, String)>,
    entities: usize,
    running: bool,
}

fn state(w: &Window) -> State {
    let c = &w.app.controller;
    State {
        prompt: c.prompt_text(),
        draft: w.app.transcript.draft().to_owned(),
        inline: w.app.test_inline_option_names(),
        options: c
            .addon_session()
            .map(|s| s.reply.options.clone())
            .unwrap_or_default(),
        builder: c.addon_builder().map(|b| b.tokens()).unwrap_or_default(),
        entities: c.document().entities.len(),
        running: c.is_running(),
    }
}

fn probe(tab: usize, category: &str, slots: impl std::ops::RangeBounds<usize>, extra: bool) {
    probe_with_source(tab, category, slots, extra, None);
}

#[derive(Clone, Copy)]
enum Source {
    Rail,
    Line,
    Closed,
    Surface,
    Cylinder,
    #[cfg(feature = "occt-brep")]
    Box,
    Stone,
    Prong,
}

fn probe_with_source(
    tab: usize,
    category: &str,
    slots: impl std::ops::RangeBounds<usize>,
    extra: bool,
    source: Option<Source>,
) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(category);
    let pick = source.map(|source| {
        let top = ViewId::LookingDown;
        match source {
            Source::Line => (
                line(&mut doc, [-5., 0., 0.], [5., 0., 0.]),
                top,
                [1., 0., 0.],
            ),
            Source::Closed => (
                tools::circle(&mut doc, [0.; 3], 5., false),
                top,
                [5., 0., 0.],
            ),
            Source::Rail => (
                tools::circle(&mut doc, [0.; 3], 9., true),
                ViewId::ThroughFinger,
                [0., 0., 9.],
            ),
            Source::Cylinder => {
                let cylinder = lamynus_core::surface_kernel::cylinder(
                    [0., 0., -2.],
                    [1., 0., 0.],
                    [0., 1., 0.],
                    3.,
                    4.,
                    &Limits::default(),
                )
                .unwrap();
                (
                    add(&mut doc, Geometry::Surface(cylinder)),
                    top,
                    [3., 0., 0.],
                )
            }
            Source::Surface => (patch(&mut doc), top, [0., 0., 1.]),
            #[cfg(feature = "occt-brep")]
            Source::Box => (
                solid_edits::block(&f, &mut doc, [-3.; 3], [3.; 3]),
                top,
                [0., 0., 3.],
            ),
            Source::Prong => {
                let (model, id, center) = jewelry::prong_source(&f);
                doc = model;
                (id, top, center)
            }
            Source::Stone => {
                let (model, id) = jewelry::stone(&f, "Size=2");
                doc = model;
                (id, top, [2., -1., 1.])
            }
        }
    });
    let initial = f.window(&doc);
    let page = visible_menu_page(&initial.app.controller, category);
    let mut failed = vec![];
    let mut tested = 0;
    for (slot, key) in page.iter().enumerate() {
        if !slots.contains(&slot) {
            continue;
        }
        let code = initial
            .app
            .controller
            .icon_addon(key)
            .unwrap_or_else(|| key.clone());
        // Some non-SubD pages also carry shortcuts to the SubD tools.
        if code.starts_with("TSClay") {
            continue;
        }
        let open = |route| {
            let mut w = f.window(&doc);
            if let Some((id, view, p)) = pick {
                w.pick(route, &[id], view, p);
                assert!(
                    w.app.controller.selected().contains(&id),
                    "{code} {route:?} source"
                );
            }
            match route {
                Route::Cmd => {
                    let _ = w.app.controller.submit(&code);
                    w.rest();
                }
                Route::Menu => w.icon(tab, category, slot),
                Route::History => {
                    w.app.controller.test_seed_recent_session(&code);
                    w.last_icon();
                }
            }
            w
        };
        let first = open(Route::Cmd);
        let options = if extra {
            first.app.test_extra_option_names()
        } else {
            first.app.test_inline_option_names()
        };
        let prefix = if extra { "buttons" } else { "options" };
        eprintln!("{prefix} {category} {} {code} {options:?}", slot + 1);
        let mut cached = Some(first);
        for option in options {
            let mut expected = None;
            for route in [Route::Cmd, Route::Menu, Route::History] {
                let mut w = cached.take().unwrap_or_else(|| open(route));
                let Some(mut rect) = w.app.command_option_token_rect(&option) else {
                    failed.push(format!("{code} {option} {route:?} missing"));
                    continue;
                };
                if extra {
                    let bounds = w.app.command_history_rect().unwrap();
                    let input = w.app.command_input_rect().unwrap();
                    assert!(
                        bounds.bottom() <= input.top(),
                        "{code} {bounds:?} overlaps {input:?}"
                    );
                    for _ in 0..4 {
                        if bounds.contains(rect.center()) {
                            break;
                        }
                        let cursor = bounds.center();
                        w.frame(vec![
                            Event::PointerMoved(cursor),
                            Event::MouseWheel {
                                unit: egui::MouseWheelUnit::Point,
                                delta: Vec2::new(0., bounds.center().y - rect.center().y),
                                phase: egui::TouchPhase::Move,
                                modifiers: Modifiers::NONE,
                            },
                        ]);
                        w.rest();
                        rect = w.app.command_option_token_rect(&option).unwrap();
                    }
                    if !bounds.contains(rect.center()) {
                        failed.push(format!(
                            "{code} {option} {route:?} outside {rect:?} {bounds:?}"
                        ));
                        continue;
                    }
                }
                if code == "BuilderGemOnSurface" && option == "Reset" {
                    w.app.controller.submit("Angle=35").unwrap();
                    w.rest();
                    rect = w.app.command_option_token_rect(&option).unwrap();
                }
                let before = state(&w);
                w.click(rect.center(), PointerButton::Primary);
                let token = w
                    .ctx
                    .data(|d| d.get_temp::<String>(egui::Id::new("test-clicked-option")));
                if token.as_ref() != Some(&option) {
                    failed.push(format!("{code} {option} {route:?} clicked {token:?}"));
                }
                if code == "BuilderGemOnSurface" && option == "Reset" {
                    let placement = w.app.controller.gem_placement_session().unwrap();
                    assert_eq!(placement.surface_params.rotation_deg, 0., "{route:?}");
                    assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                }
                let after = state(&w);
                if let Some(value) = match (code.as_str(), option.as_str()) {
                    ("CurveCurveEditToolsRefitToTolerance", "OutputLayer") => Some("Current"),
                    ("CurveFreeFormThroughPoints", "CurveType") => Some("Interpolated"),
                    ("CurveFreeFormThroughPoints", "Knots") => Some("SqrtChrd"),
                    ("CurveConvertCurveToLines", "Output") => Some("Arcs"),
                    ("SurfaceSurfaceEditToolsSoftEdit", "DirConstraint") => Some("SrfNormal"),
                    ("SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam", "Direction") => {
                        let direction = before.options.iter().find(|o| o.name == option).unwrap();
                        match direction.value.as_deref() {
                            Some("U") => Some("V"),
                            Some("V") => Some("U"),
                            other => panic!("unexpected initial seam direction {other:?}"),
                        }
                    }
                    _ => None,
                } {
                    let choice = after.options.iter().find(|o| o.name == option).unwrap();
                    assert_eq!(
                        choice.value.as_deref(),
                        Some(value),
                        "{code} {option} {route:?}"
                    );
                }
                if let Some(target) = &expected {
                    if *target != after {
                        failed.push(format!("{code} {option} {route:?} {after:?} vs {target:?}"));
                    }
                } else {
                    if before == after {
                        eprintln!("unchanged {code} {option} {}", w.app.status_line());
                    }
                    expected = Some(after);
                }
                tested += 1;
            }
        }
    }
    if pick.is_some() {
        assert!(tested > 0, "no selected-source controls in {category}");
    }
    let prefix = if extra { "button" } else { "option" };
    eprintln!("{prefix}-clicks {category} {tested}");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

macro_rules! option_tests {
    ($($test:ident: $tab:literal, $name:literal, $slots:expr;)+) => {$(
        #[test]
        #[ignore = "replays each first-prompt option across all three routes"]
        fn $test() {
            probe($tab, $name, $slots, false);
        }
    )+};
}

// Split the longest replays across test threads without sharing live controllers.
option_tests! {
    curve: 0, "Curve", ..;
    surface: 1, "Surface", ..;
    solid_first: 2, "Solid", ..16;
    solid_remaining: 2, "Solid", 16..;
    transform: 3, "Transform", ..;
    builder: 6, "Builder", ..;
    tools_profiles: 7, "Tools", ..6;
    tools_remaining: 7, "Tools", 6..;
    gems_first: 8, "Gems", ..8;
    gems_second: 8, "Gems", 8..16;
    gems_third: 8, "Gems", 16..24;
    gems_remaining: 8, "Gems", 24..;
    setting: 9, "Setting", ..;
    cutters: 10, "Cutters", ..;
}

// Separate buttons rendered above the prompt, including add-on builder values.
mod buttons {
    use super::*;
    macro_rules! button_tests {
        ($($test:ident: $tab:literal, $name:literal, $slots:expr;)+) => {$(
            #[test]
            #[ignore = "replays each extra command button across all three routes"]
            fn $test() {
                probe($tab, $name, $slots, true);
            }
        )+};
    }
    button_tests! {
        curve: 0, "Curve", ..;
        surface: 1, "Surface", ..;
        solid: 2, "Solid", ..;
        transform: 3, "Transform", ..;
        builder_first: 6, "Builder", ..3;
        builder_next: 6, "Builder", 3..8;
        builder_middle: 6, "Builder", 8..14;
        builder_last: 6, "Builder", 14..;
        tools: 7, "Tools", ..;
        gems: 8, "Gems", ..;
        setting_first: 9, "Setting", ..6;
        setting_last: 9, "Setting", 6..;
        cutters: 10, "Cutters", ..;
    }
}

// Use the same sources and picking views as the corresponding geometry replays.
// The exhaustive token sweep uses an isolated History item to avoid carrying
// unrelated edits from one option into the next.
mod selected_source {
    use super::{Source::*, *};
    macro_rules! cases {
        ($($test:ident: $tab:literal, $name:literal, $slots:expr, $extra:literal, $source:ident;)+) => {$(
            #[test]
            #[ignore = "one fresh selection and click for each option and route"]
            fn $test() {
                probe_with_source($tab, $name, $slots, $extra, Some($source));
            }
        )+};
    }

    #[cfg(feature = "occt-brep")]
    cases! {
        solids: 2, "Solid", 16.., false, Box;
    }

    cases! {
        eternity: 6, "Builder", 0..1, true, Rail;
        signet: 6, "Builder", 1..2, true, Rail;
        text: 6, "Builder", 4..5, true, Line;
        rope: 6, "Builder", 7..8, true, Line;
        nautilus: 6, "Builder", 12..13, true, Closed;
        mill: 6, "Builder", 13..14, true, Line;
        mill_area: 6, "Builder", 14..15, true, Closed;
        mill_cross: 6, "Builder", 15..16, true, Line;
        gallery: 6, "Builder", 17..18, true, Closed;
        gallery_second: 6, "Builder", 19..20, true, Closed;
        profile: 7, "Tools", 18..19, false, Closed;
        placer: 7, "Tools", 1..2, false, Rail;
        outside: 7, "Tools", 2..3, false, Rail;
        transforms: 3, "Transform", .., true, Line;
        curve: 0, "Curve", 20.., false, Line;
        surface: 1, "Surface", 16..37, false, Surface;
        surface_seam: 1, "Surface", 37.., false, Cylinder;
        gems: 8, "Gems", 5..16, false, Stone;
        cutters: 10, "Cutters", .., true, Stone;
        setting: 9, "Setting", ..6, true, Stone;
    }

    #[cfg(feature = "occt-brep")]
    cases! {
        other_solid_ops: 2, "Solid", 0..7, false, Box;
        other_solid_pick: 2, "Solid", 20..30, true, Box;
    }
    cases! {
        other_curve: 0, "Curve", ..20, false, Line;
        other_surface: 1, "Surface", ..16, false, Closed;
        other_solid_text: 2, "Solid", 7..10, true, Line;
        other_solid_create: 2, "Solid", 10..16, false, Line;
        other_builder_rings: 6, "Builder", 5..7, true, Rail;
        other_builder_grid: 6, "Builder", 8..12, true, Closed;
        other_builder_bail: 6, "Builder", 16..17, true, Closed;
        other_tools_rail: 7, "Tools", 0..1, false, Rail;
        other_tools_profile: 7, "Tools", 3..7, false, Closed;
        other_tools_target: 7, "Tools", 7..12, false, Line;
        other_tools_utility: 7, "Tools", 12..18, false, Stone;
        other_tools_object: 7, "Tools", 19..23, false, Rail;
        other_tools_surface: 7, "Tools", 23.., false, Surface;
        other_gems_curve: 8, "Gems", 0..6, false, Line;
        other_gems_surface: 8, "Gems", 10..11, false, Surface;
        selected_custom_gem: 8, "Gems", 11..12, false, Closed;
        other_gems_cluster: 8, "Gems", 16..20, false, Stone;
        other_gems_pave: 8, "Gems", 20..22, false, Surface;
        other_gems_control: 8, "Gems", 22..29, false, Stone;
        other_gems_follow: 8, "Gems", 29.., false, Stone;
        other_setting: 9, "Setting", 0..6, false, Stone;
        selected_editor: 9, "Setting", 6..7, false, Prong;
        selected_surface_prong: 9, "Setting", 7..8, false, Surface;
        other_setting_surface: 9, "Setting", 8.., true, Surface;
        other_cutters: 10, "Cutters", .., false, Stone;
    }
}
