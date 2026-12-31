// SPDX-License-Identifier: LGPL-2.1-or-later
use super::jewelry::bounds;
use super::*;

fn opts(w: &mut Window, ts: &[&str]) {
    for t in ts {
        w.app
            .controller
            .submit(t)
            .unwrap_or_else(|e| panic!("{t} {e:?} {}", w.note()));
    }
}

#[test]
fn eternity() {
    ring(1, "Eternity");
}
#[test]
fn signet() {
    ring(2, "Signet");
}
#[test]
fn clay_signet() {
    ring(3, "ClayooSignet");
}
#[test]
fn clay_ring() {
    ring(4, "ClayRing");
}
#[test]
fn raised() {
    ring(6, "RaisedBand");
}
#[test]
fn award() {
    ring(7, "AwardRing");
}
fn ring(slot: usize, cmd: &str) {
    check_ring(slot, cmd, false);
}

#[test]
fn signet_styles() {
    check_ring(2, "Signet", true);
}

#[test]
fn eternity_styles() {
    check_ring(1, "Eternity", true);
}

fn restore_style(w: &mut Window, r: Route, change: &[&str]) {
    // Carry one file across all launches, including the window used for History.
    let expected = w.app.controller.addon_builder().unwrap().values.clone();
    if r == Route::Cmd {
        opts(w, &["StyleSave=Mẫu 01"]);
    }
    opts(w, change);
    let c = &mut w.app.controller;
    let before = c.addon_builder().unwrap().revision;
    assert_ne!(c.addon_builder().unwrap().values, expected);
    assert!(c.submit("Style=missing").is_err());
    assert!(c.submit("StyleSave=  ").is_err());
    assert_eq!(c.addon_builder().unwrap().revision, before);
    if r == Route::Cmd {
        c.submit("sTyLe = Mẫu 01").unwrap();
    } else {
        w.rest();
        if panel_label(w, "Open").is_none() {
            click_panel_label(w, "Styles");
        }
        click_panel_label(w, "Open");
        click_panel_label(w, "Mẫu 01");
    }
    let c = &mut w.app.controller;
    assert_eq!(c.addon_builder().unwrap().values, expected);
    assert_eq!(c.addon_builder().unwrap().revision, before + 1);
    c.submit("Style=Mẫu 01").unwrap();
    assert_eq!(c.addon_builder().unwrap().revision, before + 1);
    assert_eq!(c.coordinator().undo_len(), 0);
    assert!(c.document().entities.is_empty());
    w.rest();
}

fn check_ring(slot: usize, cmd: &str, style: bool) {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance(cmd);
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", slot - 1),
        cmd,
        |w, _| w.app.set_dock_layout_path(Some(f.dir.join("layout.json"))),
        |w, r| {
            match slot {
                1 | 2 => {
                    let input = if slot == 1 {
                        "Sizes=2"
                    } else {
                        "TopThickness=4"
                    };
                    opts(w, &["RingSize=7", input, "Start"]);
                    if style {
                        let change = if slot == 1 {
                            "Sizes=1.5"
                        } else {
                            "TopThickness=3"
                        };
                        restore_style(w, r, &["SizeSystem=diameter", "RingSize=21", change]);
                    }
                }
                3 | 4 => opts(w, &["Diameter=16"]),
                6 => opts(w, &["RingSize=7", "Text=I", "UpdateText", "UpdateRing"]),
                7 => opts(w, &["OuterX=14", "OuterY=12"]),
                _ => unreachable!(),
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let es = &c.document().entities;
            assert!(!es.is_empty());
            let inner = if matches!(slot, 3 | 4) {
                8.
            } else {
                17.3196 / 2.
            };
            if slot == 1 {
                let mut angles = vec![];
                for e in es.values() {
                    if let Some(g) = lamynus_core::gem::gem_record_in(c.document(), e.id) {
                        let [x, y, z] = e.placement.point([0.; 3]).unwrap();
                        assert!((g.spec.length_mm - 2.).abs() < 1e-5);
                        assert!(y.abs() < 0.001 && x.hypot(z) > inner && x.hypot(z) < inner + 3.);
                        angles.push(x.atan2(z));
                    }
                }
                assert!(angles.len() > 20);
                angles.sort_by(f64::total_cmp);
                for p in angles.windows(2) {
                    assert!(
                        (p[1] - p[0] - std::f64::consts::TAU / angles.len() as f64).abs() < 0.001
                    );
                }
                return;
            }
            if slot == 6 {
                let band = es
                    .values()
                    .max_by(|a, b| {
                        let span = |e: &Entity| {
                            let [lo, hi] = bounds(e);
                            hi[0] - lo[0]
                        };
                        span(a).total_cmp(&span(b))
                    })
                    .unwrap();
                let [lo, hi] = bounds(band);
                assert!((hi[1] - lo[1] - 5.).abs() < 0.05, "{lo:?} {hi:?}");
                let r = vertices(c, band)
                    .map(|[x, _, z]| x.hypot(z))
                    .fold(f64::INFINITY, f64::min);
                assert!((r - inner).abs() < 0.05, "{r}");
                return;
            }
            let e = es
                .values()
                .filter(|e| matches!(e.geometry, Geometry::Mesh(_)))
                .max_by(|a, b| {
                    let span = |e: &Entity| {
                        let [l, h] = bounds(e);
                        h[0] - l[0]
                    };
                    span(a).total_cmp(&span(b))
                })
                .unwrap_or_else(|| {
                    panic!(
                        "{cmd} {:?}",
                        es.values()
                            .map(|e| (&e.label, e.geometry.kind()))
                            .collect::<Vec<_>>()
                    )
                });
            let [lo, hi] = bounds(e);
            if slot == 7 {
                assert!(
                    (hi[0] - lo[0] - 14.).abs() < 0.05 && (hi[1] - lo[1] - 12.).abs() < 0.05,
                    "{lo:?} {hi:?}"
                );
            } else {
                let r = jewelry::mesh_points(e)
                    .map(|[x, _, z]| x.hypot(z))
                    .fold(f64::INFINITY, f64::min);
                assert!((r - inner).abs() < 0.1, "{r} {lo:?} {hi:?}");
                if slot == 2 {
                    assert!((hi[2] - inner - 4.).abs() < 0.001);
                }
            }
        },
    );
}
#[test]
fn bail() {
    check_bail(17);
}
#[test]
fn bail_second() {
    check_bail(19);
}
fn check_bail(slot: usize) {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("bail");
    exercise(
        &f,
        &doc,
        (6, "Builder", slot - 1),
        "BailCreator",
        |w, r| {
            opts(w, &["Height=10", "Opening=4", "Thickness=1"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let [lo, hi] = bounds(e);
            assert!(
                (hi[2] - lo[2] - 10.).abs() < 0.2 && (hi[1] - lo[1] - 6.).abs() < 0.3,
                "{lo:?} {hi:?}"
            );
        },
    );
}
#[test]
fn mill_area() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("fixture");
    exercise(
        &f,
        &doc,
        (6, "Builder", 14),
        "MillArea",
        |w, r| {
            opts(w, &["Mode=fixture_outline", "FixtureX=12", "FixtureY=8"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let ps = points(outputs(&doc, c, 1)[0]);
            for [x, y, z] in ps {
                assert!(
                    z.abs() < 0.001
                        && x.abs() <= 6.001
                        && y.abs() <= 4.001
                        && ((x.abs() - 6.).abs() < 0.001 || (y.abs() - 4.).abs() < 0.001)
                );
            }
        },
    );
}
#[test]
fn mill_work() {
    line_work(14, "MillWork");
}
#[test]
fn mill_cross() {
    line_work(16, "MillWorkC");
}
#[test]
fn rope() {
    line_work(8, "Rope");
}
#[test]
fn text() {
    line_work(5, "TextOnCurve");
}
fn line_work(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [-5., 0., 0.], [5., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", slot - 1),
        cmd,
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [1., 0., 0.]),
        |w, r| {
            match slot {
                5 => opts(w, &["Text=I", "Height=2"]),
                8 => opts(w, &["Threads=3", "ThreadSize=0.6", "Twists=2", "Cap=flat"]),
                _ => opts(w, &["Size=0.5", "Spacing=0.5", "Depth=0.25"]),
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut es = outputs(
                &doc,
                c,
                match slot {
                    5 => 1,
                    8 => 3,
                    _ => 10,
                },
            );
            es.sort_by(|a, b| bounds(a)[0][0].total_cmp(&bounds(b)[0][0]));
            for (i, e) in es.iter().enumerate() {
                let [lo, hi] = bounds(e);
                let span = std::array::from_fn(|i| hi[i] - lo[i]);
                if slot == 5 {
                    assert!(
                        span[0] > 0. && span[2] > 0. && (span[1] - 2.).abs() < 0.1,
                        "{lo:?} {hi:?}"
                    );
                } else if slot == 8 {
                    assert!(
                        (span[0] - 10.).abs() < 0.35 && span[1] > 1.1 && span[2] > 1.1,
                        "{lo:?} {hi:?}"
                    );
                } else {
                    near(
                        span,
                        if slot == 14 {
                            [0.5, 0.5, 0.5]
                        } else {
                            [0.5, 1.5, 0.5]
                        },
                        0.01,
                    );
                    let x = i as f64 - 4.75;
                    near(
                        std::array::from_fn(|i| (lo[i] + hi[i]) / 2.),
                        [x, 0., if slot == 14 { 0. } else { -0.25 }],
                        0.001,
                    );
                }
            }
        },
    );
}

fn vertices<'a>(c: &'a Controller, e: &'a Entity) -> impl Iterator<Item = Point3> + 'a {
    let pts = match &e.geometry {
        Geometry::Mesh(m) => &m.vertices[..],
        #[cfg(feature = "occt-brep")]
        Geometry::Brep(_) => {
            &c.scene()
                .unwrap()
                .objects
                .iter()
                .find(|o| o.root == e.id)
                .unwrap()
                .pick_brep_display(e)
                .unwrap()
                .unwrap()
                .points[..]
        }
        _ => panic!("{}", e.label),
    };
    pts.iter().map(|&p| e.placement.point(p).unwrap())
}

#[test]
fn gallery() {
    check_gallery(18);
}
#[test]
fn gallery_second() {
    check_gallery(20);
}
fn check_gallery(slot: usize) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("gallery");
    let ps: Vec<_> = (0..=32)
        .map(|i| {
            let a = std::f64::consts::TAU * (i % 32) as f64 / 32.;
            [4.5 * a.cos(), 3. * a.sin(), 0.]
        })
        .collect();
    let a = add(
        &mut doc,
        Geometry::Curve(lamynus_core::curve_build::polyline(&ps).unwrap()),
    );
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", slot - 1),
        "Gallery",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, ps[0]),
        |w, r| {
            opts(w, &["RingSize=7", "Thickness=0.8"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let mut lo = f64::INFINITY;
            let mut hi = 0f64;
            for [x, _, z] in vertices(c, e) {
                lo = lo.min(x.hypot(z));
                hi = hi.max(x.hypot(z));
            }
            near([lo, hi, 0.], [8.6598, 9.4598, 0.], 0.02);
        },
    );
}

#[test]
fn pattern() {
    copies(12, "PatternBuilder");
}
#[test]
fn nautilus() {
    copies(13, "Nautilus");
}
fn copies(slot: usize, cmd: &str) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let a = line(&mut doc, [0.; 3], [1., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", slot - 1),
        cmd,
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [0.5, 0., 0.]),
        |w, r| {
            if slot == 12 {
                opts(w, &["Pattern=1", "XRepeat=2", "YRepeat=2", "TileSize=5"]);
            } else {
                opts(w, &["Amount=6", "Shrink=80", "Radius=5"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut radii = Vec::new();
            for e in outputs(&doc, c, if slot == 12 { 31 } else { 6 }) {
                let ps = points(e);
                let p = ps[0];
                let q = ps[64];
                let r = p[0].hypot(p[1]);
                let len = (q[0] - p[0]).hypot(q[1] - p[1]);
                assert!((len - if slot == 12 { 1. } else { r / 5. }).abs() < 1e-5);
                radii.push(r);
            }
            radii.sort_by(|a, b| b.total_cmp(a));
            if slot == 13 {
                for (i, r) in radii.iter().enumerate() {
                    assert!((r - 5. * 0.8f64.powi(i as i32)).abs() < 1e-5);
                }
            } else {
                assert!(radii[0] >= 5. && radii.last().unwrap().abs() < 1e-5);
            }
        },
    );
}

#[test]
fn free_knot() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("crossing");
    let a = line(&mut doc, [-6., -6., 0.], [6., 6., 0.]);
    let b = line(&mut doc, [-6., 6., 0.], [6., -6., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", 9),
        "FreeformKnot",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [3., 3., 0.]);
            if r == Route::Cmd {
                w.app.controller.select_objects(&[a, b]).unwrap();
            } else {
                w.click_with(
                    w.pos([-3., 3., 0.]),
                    PointerButton::Primary,
                    Modifiers::SHIFT,
                );
            }
        },
        |w, r| {
            opts(w, &["PassHeight=1", "KeepCurve=Yes"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut zs = Vec::new();
            for e in outputs(&doc, c, 2) {
                let [lo, hi] = bounds(e);
                assert!(hi[0] - lo[0] >= 12. && hi[1] - lo[1] >= 12.);
                zs.push([lo[2], hi[2]]);
            }
            zs.sort_by(|a, b| a[0].total_cmp(&b[0]));
            assert!(zs[0][0] < -0.5 && zs[1][1] > 0.5, "{zs:?}");
        },
    );
}
#[test]
fn knot() {
    check_knot(false);
}

#[test]
fn knot_styles() {
    check_knot(true);
}

fn check_knot(style: bool) {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("knot");
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", 10),
        "KnotBuilder",
        |w, _| w.app.set_dock_layout_path(Some(f.dir.join("layout.json"))),
        |w, r| {
            opts(w, &["SizeX=12", "SizeY=8"]);
            if style {
                restore_style(w, r, &["SizeX=20", "SizeY=15", "Grid=XLX/XXL"]);
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for e in c.document().entities.values() {
                for p in vertices(c, e) {
                    for i in 0..3 {
                        lo[i] = lo[i].min(p[i]);
                        hi[i] = hi[i].max(p[i]);
                    }
                }
            }
            near(
                [(hi[0] + lo[0]) / 2., (hi[1] + lo[1]) / 2., 0.],
                [0.; 3],
                0.1,
            );
            assert!(
                hi[0] - lo[0] >= 11. && hi[1] - lo[1] >= 7. && hi[2] - lo[2] > 1.,
                "{lo:?} {hi:?}"
            );
        },
    );
}

#[test]
fn invalid_styles_are_atomic() {
    let f = Fixture::new();
    let mut w = f.window(&Document::with_template_tolerance("invalid styles"));
    w.app.set_dock_layout_path(Some(f.dir.join("layout.json")));
    let file = f.dir.join("BuilderSignet-styles.json");
    fs::write(
        &file,
        r#"{
        "wrong":{"knot_grid":"X"},
        "empty":{},
        "bad":{"sg_top_width":"6","sg_bottom_width":"oops"},
        "partial":{"sg_top_width":"8"},
        "system":{"sg_size_system":"us","sg_top_width":"7"},
        "complete":{"sg_size_system":"us","sg_ring_size":"7","sg_top_width":"9"}
    }"#,
    )
    .unwrap();
    opts(&mut w, &["Signet", "SizeSystem=diameter", "RingSize=27"]);
    let c = &mut w.app.controller;
    let initial = c.addon_builder().unwrap().values.clone();
    let rev = c.addon_builder().unwrap().revision;
    for name in ["wrong", "empty", "bad", "system"] {
        assert!(c.submit(&format!("Style={name}")).is_err(), "{name}");
        assert_eq!(c.addon_builder().unwrap().values, initial);
        assert_eq!(c.addon_builder().unwrap().revision, rev);
    }
    c.submit("Style=partial").unwrap();
    c.submit("Style=complete").unwrap();
    let b = c.addon_builder().unwrap();
    assert_eq!(b.revision, rev + 2);
    assert_eq!(b.value("sg_ring_size").unwrap().display(), "7");
    assert_eq!(b.value("sg_size_system").unwrap().display(), "us");
    assert_eq!(b.value("sg_top_width").unwrap().display(), "9");
    fs::write(&file, "{broken").unwrap();
    assert!(c.submit("StyleSave=keep").is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "{broken");
    c.cancel();
    assert!(c.document().entities.is_empty());
    assert_eq!(c.coordinator().undo_len(), 0);
}

#[test]
fn signet_style_on_selected_rail() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("Style on ring rail");
    let rail = add(
        &mut doc,
        Geometry::Curve(lamynus_core::geometry::Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 0., 1.],
            radius: 10.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    fs::write(f.dir.join("BuilderSignet-styles.json"),
        r#"{"fixture":{"sg_size_system":"diameter","sg_ring_size":"14","sg_top_width":"8","sg_top_thickness":"4"}}"#).unwrap();
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", 1),
        "Signet",
        |w, r| {
            w.app.set_dock_layout_path(Some(f.dir.join("layout.json")));
            if !w.app.controller.selected().contains(&rail) {
                w.pick(r, &[rail], ViewId::ThroughFinger, [0., 0., 10.]);
            }
            assert!(w.app.controller.selected().contains(&rail));
        },
        |w, r| {
            w.rest();
            let b = w.app.controller.addon_builder().unwrap();
            let size = b.value("sg_ring_size").unwrap().clone();
            let system = b.value("sg_size_system").unwrap().clone();
            if r == Route::Cmd {
                opts(w, &["Style=fixture"]);
            } else {
                if panel_label(w, "Open").is_none() {
                    click_panel_label(w, "Styles");
                }
                click_panel_label(w, "Open");
                click_panel_label(w, "fixture");
            }
            w.rest();
            let b = w.app.controller.addon_builder().unwrap();
            assert_eq!(b.value("sg_ring_size"), Some(&size));
            assert_eq!(b.value("sg_size_system"), Some(&system));
            assert_eq!(b.value("sg_top_width").unwrap().display(), "8");
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            w.confirm_beside_dialog(r);
        },
        |c| {
            assert_eq!(c.document().entities[&rail], doc.entities[&rail]);
            let points = c
                .document()
                .entities
                .values()
                .filter(|e| matches!(e.geometry, Geometry::Mesh(_)))
                .flat_map(jewelry::mesh_points);
            let radius = points
                .map(|[x, _, z]| x.hypot(z))
                .fold(f64::INFINITY, f64::min);
            assert!((radius - 10.).abs() < 0.1, "radius {radius}");
        },
    );
}

// Two names whose only difference is beyond the width of a high-DPI window.
#[test]
fn signet_style_long_names() {
    let f = Fixture::new();
    let doc = Document::with_template_tolerance("Long style names");
    let prefix = format!("Mẫu tiếng Việt {}", "1234567890".repeat(12));
    let small = format!("{prefix} 8 mm");
    let large = format!("{prefix} 11 mm");
    let entries = serde_json::json!({
        (small.clone()): {"sg_top_width":"8"},
        (large.clone()): {"sg_top_width":"11"}
    });
    fs::write(f.dir.join("BuilderSignet-styles.json"), entries.to_string()).unwrap();
    exercise_with_setup(
        &f,
        &doc,
        (6, "Builder", 1),
        "Signet",
        |w, _| w.app.set_dock_layout_path(Some(f.dir.join("layout.json"))),
        |w, r| {
            opts(w, &["TopWidth=12"]);
            for (name, value) in [(&large, "11"), (&small, "8")] {
                if r == Route::Cmd {
                    opts(w, &[&format!("Style={name}")]);
                } else {
                    w.rest();
                    if panel_label(w, "Open").is_none() {
                        click_panel_label(w, "Styles");
                    }
                    click_panel_label(w, "Open");
                    w.rest();
                    let mut raw = lamynus_app::ui::menu_test_input(vec![]);
                    eframe::App::raw_input_hook(&mut w.app, &w.ctx, &mut raw);
                    let output = w.ctx.run_ui(raw, |ui| w.app.show(ui));
                    let (rect, clip) = output
                        .shapes
                        .iter()
                        .find_map(|s| match &s.shape {
                            egui::Shape::Text(t) if t.galley.text() == name => {
                                Some((Rect::from_min_size(t.pos, t.galley.size()), s.clip_rect))
                            }
                            _ => None,
                        })
                        .expect("style in popup");
                    assert!(
                        rect.width() <= 320. && clip.contains_rect(rect),
                        "{r:?}: name {rect:?}, clip {clip:?}"
                    );
                    w.click(rect.center(), PointerButton::Primary);
                }
                assert_eq!(
                    w.app
                        .controller
                        .addon_builder()
                        .unwrap()
                        .value("sg_top_width")
                        .unwrap()
                        .display(),
                    value
                );
                assert_eq!(w.app.controller.coordinator().undo_len(), 0);
                assert!(w.app.controller.document().entities.is_empty());
            }
            opts(w, &["Start"]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let [low, high] = bounds(outputs(&doc, c, 1)[0]);
            assert!((high[1] - low[1] - 8.).abs() < 0.05, "{low:?} {high:?}");
        },
    );
}
