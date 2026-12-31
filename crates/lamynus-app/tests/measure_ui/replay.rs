// SPDX-License-Identifier: LGPL-2.1-or-later
//! Record and click real History items, including edits and readouts.
use super::*;
use lamynus_core::{annotation::Annotation, budget::Limits};

fn submit(app: &mut MatrixApp, input: &str) {
    app.controller
        .submit(input)
        .unwrap_or_else(|e| panic!("{input}: {e}"));
}

fn check(slot: usize) {
    let (tab, index, key) = if slot == 17 {
        (2, 9, "AnalyzeBoundingBox")
    } else {
        (3, slot, lamynus_app::menu_catalog::MEASURE[slot])
    };
    let feature = lamynus_app::icons::feature_for(key).unwrap();
    let mut doc = Document::with_template_tolerance("measure replay");
    let mut selected = None;
    if matches!(slot, 2 | 3 | 9 | 10 | 17) {
        let geometry = if matches!(slot, 2 | 17) {
            three_four_five()
        } else {
            Geometry::Curve(Curve::Circle {
                center: [2., 3., 0.],
                x: [1., 0., 0.],
                y: [0., 1., 0.],
                radius: 5.,
                domain: [0., std::f64::consts::TAU],
                angle_domain: None,
            })
        };
        let e = Entity::new("source", geometry, None);
        selected = Some(e.id);
        doc.entities.insert(e.id, e);
    }
    let mut app = MatrixApp::new(doc).unwrap();
    if (13..=16).contains(&slot) {
        let setup: &[&str] = if slot == 13 {
            &["TextBlock", "5,6,0", "Original"]
        } else {
            &["Dim", "0,0,0", "10,0,0", "2,4,0"]
        };
        for input in setup {
            submit(&mut app, input);
        }
        selected = app.controller.document().entities.keys().next().copied();
    }
    let ctx = egui::Context::default();
    let before = app.controller.document().entities.clone();
    let undo = app.undo_len();
    let inputs: &[&str] = match slot {
        0 => &["0,0,0", "1,0,0", "0,0,0", "0,1,0"],
        1 => &["0,0,0", "3,4,0"],
        4 | 8 => &["0,0,0", "3,4,0", "1,8,0"],
        5 => &["0,0,0", "3,4,0", "8,1,0"],
        6 => &["0,0,0", "1,0,0", "0,1,0", "3,3,0"],
        7 => &["Angle=90", "0,0,0", "3,4,0", "8,1,0"],
        9 | 10 => &["12,12,0"],
        11 => &["0,0,0", "3,4,0", "5,6,0", "Label"],
        12 => &["5,6,0", "Label"],
        13 => &["Edited"],
        14 => &["Point2=W20,0,0", ""],
        16 => &["Height=4", ""],
        _ => &[],
    };
    for route in ["CMD", "Menu", "History"] {
        let count = app.controller.recent().len();
        app.controller.clear_selection();
        if let Some(id) = selected {
            app.select_objects(&[id]).unwrap();
        }
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        assert!(app.controller.take_measurement_label().is_none());
        let history_len = app.transcript.history().len();
        match route {
            "CMD" => submit(&mut app, key),
            "Menu" => {
                let at = app.top_menu_rect(tab).unwrap().center();
                click(&mut app, &ctx, at);
                frame(&mut app, &ctx, vec![]);
                let pos = app.rail_icon_rects[count + 2 + index].center();
                click(&mut app, &ctx, pos);
            }
            _ => {
                assert_eq!(app.controller.recent().back().unwrap(), feature);
                let pos = app.rail_icon_rects[count - 1].center();
                click(&mut app, &ctx, pos);
            }
        }
        for input in inputs {
            submit(&mut app, input);
        }
        assert!(!app.controller.is_running(), "{key} {route}");
        assert_eq!(app.controller.recent().len(), count + 1, "{key} {route}");
        assert_eq!(
            app.controller.recent().back().unwrap(),
            feature,
            "{key} {route}"
        );
        assert_eq!(app.controller.repeat_slot(), Some(feature));
        if slot < 4 || slot == 17 {
            let expected = match slot {
                0 => "Angle = 90 deg",
                1 => "Distance = 5 mm",
                2 => "Length = 5 mm",
                3 => "Radius = 5 mm",
                _ => "Bounding Box = 3 x 4 x 0 mm, center (1.5, 2, 0)",
            };
            let label = app.controller.take_measurement_label();
            assert!(
                label.as_deref() == Some(expected)
                    || app.transcript.history()[history_len..]
                        .lines()
                        .any(|l| l == expected),
                "{key} {route}: {label:?} {}",
                app.transcript.history()
            );
        } else {
            let a = app
                .controller
                .document()
                .entities
                .values()
                .find(|e| e.extensions.contains_key(lamynus_core::annotation::SLOT))
                .unwrap();
            if slot >= 13 {
                assert_eq!(Some(a.id), selected);
            }
            let record = Annotation::read(a).unwrap();
            match slot {
                4..=10 => {
                    let expected = [3., 4., 90., 4., 5., 10., 5.][slot - 4];
                    assert!(
                        (record.layout(&Limits::default()).unwrap().value.unwrap() - expected)
                            .abs()
                            < 1e-8
                    );
                }
                11 | 12 => assert_eq!(record.text.as_deref(), Some("Label")),
                13 => assert_eq!(record.text.as_deref(), Some("Edited")),
                14 => assert_eq!(record.points[1], [20., 0., 0.]),
                15 => assert_eq!(record.text_point, [5., 4., 0.]),
                16 => assert_eq!(record.style.height_mm, 4.),
                _ => unreachable!(),
            }
            assert_eq!(app.undo_len(), undo + 1);
            let result = app.controller.document().entities.clone();
            app.controller.undo().unwrap();
            app.controller.redo().unwrap();
            assert_eq!(app.controller.document().entities, result);
            app.controller.undo().unwrap();
        }
        assert_eq!(app.undo_len(), undo);
        assert_eq!(app.controller.document().entities, before);
        eprintln!("measured {key} {route}");
    }
}
#[test]
fn measure_readouts_and_bounding_box_replay() {
    for slot in [0, 1, 2, 3, 17] {
        check(slot);
    }
}
#[test]
fn measure_dimensions_replay() {
    for slot in 4..=10 {
        check(slot);
    }
}
#[test]
fn measure_notes_and_edits_replay() {
    for slot in 11..=16 {
        check(slot);
    }
}
#[test]
fn incomplete_or_failed_readouts_keep_last_success() {
    let (mut app, _, id) = app_with_line();
    app.select_objects(&[id]).unwrap();
    submit(&mut app, "AnalyzeLength");
    let old = app.controller.recent().clone();
    submit(&mut app, "AnalyzeDistance");
    submit(&mut app, "Continuous=Yes");
    submit(&mut app, "0,0,0");
    submit(&mut app, "3,4,0");
    submit(&mut app, "Cancel");
    app.controller.clear_selection();
    assert!(app.controller.submit("AnalyzeRadius").is_err());
    assert_eq!(app.controller.recent(), &old);
    assert_eq!(app.controller.repeat_slot(), old.back().map(String::as_str));
}
