// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_addon_abi::session::Plane;
use lamynus_addon_abi::session::{apply, dist};
use serde_json::Value;

fn event(command: &str, input: Input, selection: Vec<Selected>, settings: Value) -> Event {
    Event {
        command: command.into(),
        input,
        state: Value::Null,
        plane: Plane::default(),
        selection,
        pick: None,
        settings: serde_json::from_value(settings).unwrap(),
    }
}

fn run(command: &str, selection: Vec<Selected>, settings: Value, inputs: Vec<Input>) -> Reply {
    let mut e = event(command, Input::Start, selection, settings);
    let mut r = Builders::step(&e).unwrap();
    for i in inputs {
        e.state = r.state.clone();
        e.input = i;
        r = Builders::step(&e).unwrap();
        assert!(r.error.is_none(), "{command}: {:?} ({})", r.error, r.prompt);
    }
    assert!(r.done, "{command}: {}", r.prompt);
    r
}

fn curve(points: Vec<Vec3>, closed: bool) -> Selected {
    Selected {
        id: "c".into(),
        kind: "curve".into(),
        name: "c".into(),
        bbox: [[0.0; 3], [1.0; 3]],
        points,
        closed,
        ..Default::default()
    }
}

fn box_sel(id: &str) -> Selected {
    Selected {
        id: id.into(),
        kind: "mesh".into(),
        name: id.into(),
        bbox: [[-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]],
        ..Default::default()
    }
}

fn inner_radius(m: &Mesh) -> f64 {
    // The smallest distance from the ring axis (world Y) of any vertex.
    m.vertices
        .iter()
        .map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt())
        .fold(f64::MAX, f64::min)
}

#[test]
fn ring_sizes() {
    assert!((inner_diameter("us", 7.0) - 17.3196).abs() < 1e-9);
    assert!((inner_diameter("iso", 54.0) - 54.0 / PI).abs() < 1e-12);
    assert_eq!(inner_diameter("diameter", 18.0), 18.0);
}

#[test]
fn rings_are_closed_and_fit_the_finger() {
    for (cmd, set) in [
        (
            SUBD_RING,
            json!({"sdr_ring_size": 7, "sdr_profile": "comfort"}),
        ),
        (SUBD_RING, json!({"sdr_ring_size": 7, "sdr_profile": "d"})),
        (
            SUBD_RING,
            json!({"sdr_ring_size": 7, "sdr_profile": "knife"}),
        ),
        (SIGNET, json!({"sg_ring_size": 7})),
        (SUBD_SIGNET, json!({"sds_ring_size": 7})),
        (RAISED, json!({"rb_ring_size": 7})),
    ] {
        let r = run(cmd, vec![], set, vec![Input::Enter]);
        let m = mesh_of(&r.create[0]);
        assert!(m.is_closed(), "{cmd}");
        assert!(m.volume() > 0.0, "{cmd} {}", m.volume());
        let ir = inner_radius(&m);
        assert!((ir - 17.3196 / 2.0).abs() < 0.2, "{cmd}: inner radius {ir}");
    }
    // The signet's top is flat at the top height.
    let r = run(
        SIGNET,
        vec![],
        json!({"sg_ring_size": 7, "sg_top_height": 4.0}),
        vec![Input::Enter],
    );
    let b = mesh_of(&r.create[0]).bbox();
    assert!((b[1][2] - (17.3196 / 2.0 + 4.0)).abs() < 1e-6, "{b:?}");
}

#[test]
fn eternity_band_fills_the_circle() {
    let r = run(
        ETERNITY,
        vec![],
        json!({"et_ring_size": 7, "et_sizes": "2.0", "et_spacing": 0.1}),
        vec![Input::Enter],
    );
    let stones: Vec<&Geo> = r
        .create
        .iter()
        .filter(|g| matches!(g, Geo::Mesh { meta: Some(_), .. }))
        .collect();
    let cutters = r
        .create
        .iter()
        .filter(|g| matches!(g, Geo::Mesh { layer: Some(l), .. } if l == "Cutting"))
        .count();
    assert!(stones.len() > 25, "{}", stones.len());
    assert_eq!(cutters, stones.len());
    // Neighbouring girdles keep the gap.
    let c: Vec<Vec3> = stones
        .iter()
        .map(|g| match g {
            Geo::Mesh { meta: Some(m), .. } => {
                let a = m["center"].as_array().unwrap();
                [
                    a[0].as_f64().unwrap(),
                    a[1].as_f64().unwrap(),
                    a[2].as_f64().unwrap(),
                ]
            }
            _ => unreachable!(),
        })
        .collect();
    let d = dist(c[0], c[1]);
    assert!(d > 2.0 + 0.09, "{d}");
    // Alternating sizes close with whole repeats.
    let a = around_circle(10.0, &[2.0, 1.0], 0.1);
    assert_eq!(a.len() % 2, 0);
    assert_eq!(a[0].1, 2.0);
    assert_eq!(a[1].1, 1.0);
}

#[test]
fn text_rope_jump_and_knots() {
    let line = curve(
        (0..=100).map(|k| [k as f64 * 0.3, 0.0, 0.0]).collect(),
        false,
    );
    let r = run(
        TEXT_ON_CURVE,
        vec![line.clone()],
        json!({"toc_text": "AB", "toc_font": "single_stroke", "toc_solid": false, "toc_height": 2.0}),
        vec![Input::Enter],
    );
    assert_eq!(
        r.create.len(),
        lamynus_addon_geom::shapes::glyph('A').len() + lamynus_addon_geom::shapes::glyph('B').len()
    );
    // TrueType 2D outline and 3D solid modes (when a system font is installed).
    if crate::fonts::find("Arial", false, false).is_some() {
        let tt_2d = run(
            TEXT_ON_CURVE,
            vec![line.clone()],
            json!({"toc_text": "OB", "toc_font": "Arial", "toc_solid": false, "toc_height": 2.0}),
            vec![Input::Enter],
        );
        assert!(tt_2d.create.iter().all(|g| matches!(g, Geo::Polyline { closed: true, .. })));
        let tt_3d = run(
            TEXT_ON_CURVE,
            vec![line.clone()],
            json!({"toc_text": "Lamynus", "toc_font": "Arial", "toc_height": 2.0}),
            vec![Input::Enter],
        );
        assert!(tt_3d.create.len() >= 3);
        assert!(tt_3d.create.iter().all(|g| mesh_of(g).is_closed() && mesh_of(g).volume() > 0.0));
    }
    let r = run(
        TEXT_ON_CURVE,
        vec![line],
        json!({"toc_text": "Lamynus"}),
        vec![Input::Enter],
    );
    assert!(r.create.iter().all(|g| mesh_of(g).is_closed()));
    let r = run(ROPE, vec![], json!({"rope_ring": true, "rope_strands": 3}), vec![Input::Enter]);
    assert_eq!(r.create.len(), 3);
    assert!(r.create.iter().all(|g| mesh_of(g).is_closed()));
    let r = run(
        JUMP,
        vec![],
        json!({"jr_diameter": 5.0, "jr_wire": 1.0}),
        vec![Input::Enter],
    );
    let b = mesh_of(&r.create[0]).bbox();
    assert!(
        (b[1][0] - b[0][0] - 7.0).abs() < 0.05,
        "outside = inside + 2 wires: {b:?}"
    );
    // A figure-eight crosses itself once: one strand goes over, the other under.
    let eight: Vec<Vec3> = (0..200)
        .map(|k| {
            let t = TAU * k as f64 / 200.0;
            [10.0 * t.sin(), 5.0 * (2.0 * t).sin(), 0.0]
        })
        .collect();
    let flat: Vec<[f64; 2]> = eight.iter().map(|p| [p[0], p[1]]).collect();
    let z = weave(&flat, true, 1.0, 2.0);
    assert!(
        z.iter().cloned().fold(f64::MIN, f64::max) > 0.45
            && z.iter().cloned().fold(f64::MAX, f64::min) < -0.45
    );
    let r = run(
        FREEFORM_KNOT,
        vec![curve(eight, true)],
        json!({}),
        vec![Input::Enter],
    );
    assert!(mesh_of(&r.create[0]).is_closed());
    let r = run(
        KNOT,
        vec![],
        json!({}),
        vec![Input::Point { point: [0.0; 3] }],
    );
    assert!(mesh_of(&r.create[0]).volume() > 0.0);
}

#[test]
fn patterns_and_nautilus_copy_the_selection() {
    let obj = Selected {
        id: "o".into(),
        kind: "mesh".into(),
        bbox: [[0.0; 3], [1.0; 3]],
        ..Default::default()
    };
    let r = run(
        PATTERN,
        vec![obj.clone()],
        json!({"pat_x_repeat": 2, "pat_y_repeat": 2, "pat_size": 5.0}),
        vec![Input::Enter],
    );
    let op = r.transform.unwrap();
    assert!(op.keep_original);
    assert_eq!(op.matrices.len(), 2 * 2 * 8 - 1);
    // The diagonal mirror swaps x and y.
    let m = pattern_matrices(
        &event(PATTERN, Input::Enter, vec![], json!({})),
        5.0,
        1,
        1,
        true,
    );
    let p = apply(&m[4], [2.0, 1.0, 0.0]);
    assert!(dist(p, [1.0, 2.0, 0.0]) < 1e-9, "{p:?}");
    let r = run(
        NAUTILUS,
        vec![obj],
        json!({"nau_amount": 10}),
        vec![Input::Enter],
    );
    assert_eq!(r.transform.unwrap().matrices.len(), 10);
}

#[test]
fn mill_work_cutters() {
    let circle = curve(
        (0..128)
            .map(|k| {
                let t = TAU * k as f64 / 128.0;
                [10.0 * t.cos(), 10.0 * t.sin(), 0.0]
            })
            .collect(),
        true,
    );
    let r = run(
        MILL_WORK,
        vec![circle.clone()],
        json!({"mw_size": 0.5, "mw_spacing": 0.1}),
        vec![Input::Enter],
    );
    let n = (TAU * 10.0 / 0.6f64).floor() as usize;
    assert!(
        (r.create.len() as i64 - n as i64).abs() <= 1,
        "{} vs {n}",
        r.create.len()
    );
    let r = run(
        MILL_WORK_C,
        vec![circle.clone()],
        json!({}),
        vec![Input::Enter],
    );
    assert!(!r.create.is_empty());
    let r = run(
        MILL_AREA,
        vec![circle],
        json!({"mla_cross": false, "mla_spacing": 1.0}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(), 20);
    assert!(r.create.iter().all(|g| mesh_of(g).is_closed()));
}

#[test]
fn award_top_and_every_command_starts() {
    let r = run(AWARD, vec![], json!({"aw_stone": 4.0}), vec![Input::Enter]);
    assert_eq!(r.create.len(), 2);
    assert!(mesh_of(&r.create[0]).volume() > 0.0);
    for c in Builders::SESSION_COMMANDS {
        let r = Builders::step(&event(c, Input::Start, vec![], json!({}))).unwrap();
        assert!(!r.done && !r.prompt.is_empty(), "{c}");
    }
}

#[test]
fn ring_rail_autodetect_and_eternity_vchs() {
    let r = 10.0;
    let ring_rail: Vec<[f64; 3]> = (0..=48)
        .map(|i| {
            let t = i as f64 / 48.0 * std::f64::consts::TAU;
            [r * t.cos(), 0.0, r * t.sin()]
        })
        .collect();
    let rail_sel = curve(ring_rail, true);
    let rep = Builders::step(&event(
        ETERNITY,
        Input::Start,
        vec![rail_sel.clone()],
        json!({"et_sizes": "2.0,3.0", "et_channel": true, "et_band": true, "et_channel_depth": 1.2, "et_extra_height": 1.5}),
    ))
    .unwrap();
    let handles = rep.state["builder_handles"].as_array().unwrap();
    assert_eq!(handles.len(), 6, "Eternity must expose 6 VCH handles");
    assert_eq!(rep.state["can_accept"].as_bool(), Some(true));
    // Verify ring diameter came from ring_rail (~20 mm inner diameter -> larger stone count or span)
    assert!(rep.preview.len() >= 10);

    // Cut Bottom + 2-Shape Signet (6 main + sg_middle_width + 3 Cut Bottom handles = 10 VCHs)
    let s = Builders::step(&event(
        SIGNET,
        Input::Start,
        vec![],
        json!({
            "sg_mode": "two_shape",
            "sg_middle_width": 7.5,
            "sg_cut_bottom": true,
            "sg_bottom_width": 6.0,
            "sg_bottom_width_scale": 1.5,
            "sg_bottom_length_scale": 1.4,
            "sg_bottom_cut_angle": 25.0,
        }),
    ))
    .unwrap();
    let s_handles = s.state["builder_handles"].as_array().unwrap();
    assert_eq!(s_handles.len(), 10);
    assert!(s_handles.iter().any(|h| h["id"] == "sg_middle_width"));
    assert!(s_handles.iter().any(|h| h["id"] == "sg_bottom_length_scale"));
    assert!(mesh_of(&s.preview[0]).is_closed());

    // Multi-shape Eternity Gem List ("round:2.0,princess:2.5")
    let et_mix = run(
        ETERNITY,
        vec![],
        json!({"et_sizes": "round:2.0,princess:2.5"}),
        vec![Input::Enter],
    );
    assert!(et_mix.create.len() >= 10);
}

#[test]
fn clayoo_rings_handles_and_raised_band_options() {
    let ss = Builders::step(&event(
        SUBD_SIGNET,
        Input::Start,
        vec![],
        json!({"sds_corner_width": 1.6, "sds_corner_depth": 0.9}),
    ))
    .unwrap();
    assert_eq!(
        ss.state["builder_handles"].as_array().unwrap().len(),
        10,
        "SubD Signet must expose 10 profile/seal VCH handles"
    );
    assert!(mesh_of(&ss.preview[0]).is_closed());

    let sr = Builders::step(&event(
        SUBD_RING,
        Input::Start,
        vec![],
        json!({"sdr_profile": "oval", "sdr_segments": 6, "sdr_left_segments": 3, "sdr_right_segments": 3}),
    ))
    .unwrap();
    assert_eq!(sr.state["builder_handles"].as_array().unwrap().len(), 6);
    assert!(mesh_of(&sr.preview[0]).is_closed());

    // Raised band: raised (+) and sunken (-) + custom text curve + guide lines
    for rh in [0.8_f64, -0.6_f64] {
        let rb = Builders::step(&event(
            RAISED,
            Input::Start,
            vec![],
            json!({"rb_raised_height": rh, "rb_text": "Lamynus", "rb_show_guide": true}),
        ))
        .unwrap();
        assert!(rb.state["builder_handles"].as_array().unwrap().is_empty());
        assert!(rb.preview.len() >= 4, "Raised band should include guide curves when rb_show_guide=true");
        if rh > 0.0 {
            assert!(mesh_of(&rb.preview[0]).is_closed());
        } else {
            assert!(mesh_of(&rb.preview[0]).volume() > 0.0);
        }
    }
}

#[test]
fn award_steps_and_text_on_curve_options() {
    let aw = run(
        AWARD,
        vec![],
        json!({
            "aw_outer_rail": "octagonal",
            "aw_inner_rail": "square",
            "aw_top_mode": "starburst",
            "aw_bevel": true,
            "aw_bevel_height": 1.2,
            "aw_bezel": true,
            "aw_bezel_shape": "bevel",
            "aw_bezel_width": 1.0,
            "aw_bezel_height": 0.8,
            "aw_flutes": true,
            "aw_flute_shape": "v",
            "aw_flutes_count": 6,
            "aw_flutes_z_angle": 15.0,
            "aw_flutes_x_angle": 10.0,
            "aw_flutes_z_offset": 0.1,
            "aw_text": "CHAMP",
            "aw_mirror_angle": true,
            "aw_start_angle": -45.0,
            "aw_text_top_offset": 0.2,
            "aw_stone": 4.0,
            "aw_union": true,
        }),
        vec![Input::Enter],
    );
    assert!(aw.create.len() > 2, "Award with flutes and text should create multiple solids");
    assert!(mesh_of(&aw.create[0]).volume() > 0.0);

    // Award Artwork Mode: closed planar curve extruded onto top
    let art = curve(
        vec![[-2.0, -2.0, 0.0], [2.0, -2.0, 0.0], [2.0, 2.0, 0.0], [-2.0, 2.0, 0.0]],
        true,
    );
    let aw_art = run(
        AWARD,
        vec![art.clone(), {
            let mut other = art.clone();
            other.id = "other".into();
            for point in &mut other.points { point[0] += 6.; }
            other
        }],
        json!({"aw_artwork_mode": true, "aw_text_height": 0.6}),
        vec![Input::Enter],
    );
    let art_bounds = aw_art.create.iter()
        .filter(|g| matches!(g, Geo::Mesh { name, .. } if name == "Award artwork"))
        .map(|g| mesh_of(g).bbox()).collect::<Vec<_>>();
    assert_eq!(art_bounds.len(), 2);
    assert!(art_bounds[0][1][0] < art_bounds[1][0][0]);
    let mut nonplanar = art;
    nonplanar.points[0][2] = 1.;
    let invalid = Builders::step(&event(AWARD, Input::Enter, vec![nonplanar], json!({"aw_artwork_mode":true}))).unwrap();
    assert!(!invalid.done && invalid.create.is_empty());

    let rail = curve(vec![[-10., 0., 0.], [10., 0., 0.]], false);
    let t_rep = Builders::step(&event(
        TEXT_ON_CURVE,
        Input::Start,
        vec![rail.clone()],
        json!({
            "toc_text": "ABC",
            "toc_align": "right",
            "toc_orientation": "top",
            "toc_bold": true,
            "toc_italic": true,
            "toc_mirror_x": true,
            "toc_both_sides": true,
            "toc_start_frac": 0.1,
            "toc_end_frac": 0.9,
        }),
    ))
    .unwrap();
    let handles = t_rep.state["builder_handles"].as_array().unwrap();
    assert_eq!(handles.len(), 2, "TextOnCurve must expose 2 red Start/End dot handles");
    assert_eq!(handles[0]["kind"], "dot");
    assert!(!t_rep.preview.is_empty());
}

#[test]
fn knots_patterns_and_mill_builders_complete() {
    // Multi-curve freeform knot + KeepCurve=false
    let mut c1 = curve(vec![[-6., -6., 0.], [6., 6., 0.]], false);
    c1.id = "c1".into();
    let mut c2 = curve(vec![[-6., 6., 0.], [6., -6., 0.]], false);
    c2.id = "c2".into();
    let ffk = Builders::step(&event(
        FREEFORM_KNOT,
        Input::Enter,
        vec![c1, c2],
        json!({"ffk_keep_curve": false, "ffk_nurbs": true, "ffk_pass": 1.0}),
    ))
    .unwrap();
    assert!(ffk.done);
    assert!(!ffk.create.is_empty());
    assert_eq!(ffk.delete.len(), 2, "KeepCurve=false should delete input curves");

    // Knot Grid with L, X, . and center knot
    let k = Builders::step(&event(
        KNOT,
        Input::Enter,
        vec![],
        json!({
            "knot_columns": 4,
            "knot_rows": 3,
            "knot_grid": "XX.L/XLLX/.XXX",
            "knot_center": true,
            "knot_nurbs": true,
        }),
    ))
    .unwrap();
    assert!(k.done);
    assert!(k.create.len() >= 2);

    // Pattern 1..=40 + can_accept=false without selection
    let empty_pat = Builders::step(&event(PATTERN, Input::Start, vec![], json!({}))).unwrap();
    assert_eq!(empty_pat.state["can_accept"].as_bool(), Some(false));
    let obj = box_sel("b");
    for pat_id in [1, 10, 20, 30, 40] {
        let p = Builders::step(&event(
            PATTERN,
            Input::Start,
            vec![obj.clone()],
            json!({"pat_pattern": pat_id, "pat_show_triangles": true, "pat_x_scale": 1.2, "pat_y_scale": 0.9}),
        ))
        .unwrap();
        assert_eq!(p.state["can_accept"].as_bool(), Some(true));
        assert!(!p.preview.is_empty());
    }

    // Nautilus spiral curve & 2 VCH handles
    let nau = Builders::step(&event(
        NAUTILUS,
        Input::Start,
        vec![obj.clone()],
        json!({"nau_spiral_curve": true, "nau_amount": 12}),
    ))
    .unwrap();
    assert_eq!(nau.state["builder_handles"].as_array().unwrap().len(), 2);

    // MillWork Across length + MillArea handles
    let rail = curve(
        (0..=24)
            .map(|i| {
                let a = i as f64 / 24.0 * std::f64::consts::TAU;
                [6.0 * a.cos(), 6.0 * a.sin(), 0.0]
            })
            .collect(),
        true,
    );
    let mwc = Builders::step(&event(
        MILL_WORK_C,
        Input::Start,
        vec![rail.clone()],
        json!({"mw_length": 4.5, "mw_depth": 1.2}),
    ))
    .unwrap();
    assert_eq!(mwc.state["builder_handles"].as_array().unwrap().len(), 3);
    let mla = Builders::step(&event(MILL_AREA, Input::Start, vec![rail], json!({}))).unwrap();
    assert_eq!(mla.state["builder_handles"].as_array().unwrap().len(), 3);

    // Rope strands clamped to 1..=6 (Matrix 9 Addendum p.88) and Jump Ring RailProfileHeight/Width
    let rp = run(ROPE, vec![], json!({"rope_ring": true, "rope_strands": 12}), vec![Input::Enter]);
    assert_eq!(rp.create.len(), 6);
    let jr = run(
        JUMP,
        vec![],
        json!({"jr_rail_height": 7.0, "jr_rail_width": 5.0, "jr_shape": "inside"}),
        vec![Input::Enter],
    );
    assert_eq!(jr.create.len(), 1);
    let bb = mesh_of(&jr.create[0]).bbox();
    assert!(bb[1][0] - bb[0][0] > bb[1][1] - bb[0][1] + 1.0);
}

#[test]
fn goi_b_manual_depth_features() {
    // 1) TrueType Raised Band (raised + sunken) and Award Ring text
    if crate::fonts::find("Arial", false, false).is_some() {
        for rh in [0.6, -0.5] {
            let rb = run(
                RAISED,
                vec![],
                json!({"rb_font": "Arial", "rb_bold": true, "rb_text": "Lamynus", "rb_raised_height": rh}),
                vec![Input::Enter],
            );
            assert!(!rb.create.is_empty());
            if rh > 0.0 {
                assert!(rb.create.len() >= 4, "Raised band should include extruded TrueType glyphs");
                assert!(rb.create.iter().all(|g| mesh_of(g).is_closed() && mesh_of(g).volume() > 0.0));
            } else {
                assert!(mesh_of(&rb.create[0]).volume() > 0.0);
            }
        }
        let aw = run(
            AWARD,
            vec![],
            json!({
                "aw_bezel": true,
                "aw_text": "CHAMPS",
                "aw_font": "Arial",
                "aw_text_height": 0.45,
            }),
            vec![Input::Enter],
        );
        assert!(aw
            .create
            .iter()
            .any(|g| matches!(g, Geo::Mesh { name, .. } if name == "Award text")));
    }

    // 2) Nautilus Builder on closed circle curve -> spiral + chamber ribs + 2 VCHs
    let circle = curve(
        (0..=48)
            .map(|i| {
                let a = i as f64 / 48.0 * TAU;
                [8.0 * a.cos(), 8.0 * a.sin(), 0.0]
            })
            .collect(),
        true,
    );
    let nau_step = Builders::step(&event(
        NAUTILUS,
        Input::Start,
        vec![circle.clone()],
        json!({"nau_amount": 18, "nau_length": 2.0, "nau_chambers": 10}),
    ))
    .unwrap();
    assert_eq!(nau_step.state["builder_handles"].as_array().unwrap().len(), 2);
    let nau_done = run(
        NAUTILUS,
        vec![circle.clone()],
        json!({"nau_amount": 18, "nau_length": 2.0, "nau_chambers": 10}),
        vec![Input::Enter],
    );
    assert_eq!(nau_done.create.len(), 11, "1 spiral + 10 chamber curves");
    assert!(nau_done
        .create
        .iter()
        .all(|g| matches!(g, Geo::Polyline { closed: false, .. })));

    // 3) Pattern Builder: two guide triangles (Triangle 1 Set A vs Triangle 2 Set B) via per_object
    let obj_a = Selected {
        id: "obj_tri1".into(),
        kind: "mesh".into(),
        bbox: [[2.5, 0.5, 0.0], [3.5, 1.5, 1.0]],
        ..Default::default()
    };
    let obj_b = Selected {
        id: "obj_tri2".into(),
        kind: "mesh".into(),
        bbox: [[0.5, 2.5, 0.0], [1.5, 3.5, 1.0]],
        ..Default::default()
    };
    let pat_auto = Builders::step(&event(
        PATTERN,
        Input::Enter,
        vec![obj_a.clone(), obj_b.clone()],
        json!({"pat_pattern": 2, "pat_x_repeat": 2, "pat_y_repeat": 2}),
    ))
    .unwrap();
    assert!(pat_auto.done);
    assert_eq!(pat_auto.state["pat_set1_count"].as_u64(), Some(1));
    assert_eq!(pat_auto.state["pat_set2_count"].as_u64(), Some(1));
    let op_auto = pat_auto.transform.unwrap();
    assert!(!op_auto.per_object.is_empty());
    assert!(op_auto.per_object.iter().any(|m| m.id == "obj_tri1"));
    assert!(op_auto.per_object.iter().any(|m| m.id == "obj_tri2"));

    let pat_explicit = Builders::step(&event(
        PATTERN,
        Input::Enter,
        vec![obj_a, obj_b],
        json!({"pat_pattern": 7, "pat_set1_ids": "obj_tri1", "pat_set2_ids": "obj_tri2"}),
    ))
    .unwrap();
    assert!(!pat_explicit.transform.unwrap().per_object.is_empty());

    // 4) Freeform Knot: intersection split + 3 groups (Cross / Loop X / Loop Y)
    let c1 = curve(vec![[-6.0, -6.0, 0.0], [6.0, 6.0, 0.0]], false);
    let c2 = curve(vec![[-6.0, 6.0, 0.0], [6.0, -6.0, 0.0]], false);
    let ffk_start = Builders::step(&event(
        FREEFORM_KNOT,
        Input::Start,
        vec![c1.clone(), c2.clone()],
        json!({}),
    ))
    .unwrap();
    assert_eq!(ffk_start.state["ffk_crossing_count"].as_u64(), Some(1));
    assert_eq!(ffk_start.state["ffk_split_count"].as_u64(), Some(4));

    let ffk_groups = run(
        FREEFORM_KNOT,
        vec![c1, c2],
        json!({
            "ffk_cross_segs": "1,4",
            "ffk_loop_x_segs": "2",
            "ffk_loop_y_segs": "3",
        }),
        vec![Input::Enter],
    );
    assert_eq!(ffk_groups.create.len(), 4);
    assert!(ffk_groups
        .create
        .iter()
        .any(|g| matches!(g, Geo::Mesh { name, .. } if name == "Knot (Cross)")));
    assert!(ffk_groups
        .create
        .iter()
        .any(|g| matches!(g, Geo::Mesh { name, .. } if name == "Knot (Loop X)")));
    assert!(ffk_groups
        .create
        .iter()
        .any(|g| matches!(g, Geo::Mesh { name, .. } if name == "Knot (Loop Y)")));

    // 5) MillWork Toolpath CAM, MillWorkC Rotary C CAM, and MillArea Fixture CAM
    let mw_cam = run(
        MILL_WORK,
        vec![circle.clone()],
        json!({
            "mw_mode": "toolpath",
            "mw_depth": 0.6,
            "mw_stepdown": 0.2,
            "mw_tool_diameter": 1.0,
            "mw_safe_z": 4.0,
        }),
        vec![Input::Enter],
    );
    assert_eq!(mw_cam.create.len(), 3);
    assert!(mw_cam
        .create
        .iter()
        .all(|g| matches!(g, Geo::Polyline { closed: false, .. })));

    let mwc_cam = run(
        MILL_WORK_C,
        vec![circle.clone()],
        json!({"mw_mode": "toolpath", "mw_depth": 0.5, "mw_stepdown": 0.25}),
        vec![Input::Enter],
    );
    assert_eq!(mwc_cam.create.len(), 2);

    let mla_cam = run(
        MILL_AREA,
        vec![],
        json!({
            "mla_mode": "fixture_cam",
            "mla_tool_diameter": 2.0,
            "mla_stepover": 75.0,
            "mla_depth": 0.6,
            "mla_stepdown": 0.3,
            "mla_cross": true,
        }),
        vec![Input::Enter],
    );
    assert_eq!(mla_cam.create.len(), 5, "1 boundary + 2 Z * 2 cross passes");
}

#[test]
fn manual_curve_inputs_and_fixture_outline() {
    let empty = Builders::step(&event(ROPE, Input::Enter, vec![], json!({}))).unwrap();
    assert!(!empty.done && empty.create.is_empty());
    let source = curve(vec![[2., 0., 1.], [12., 0., 1.]], false);
    let rope = run(
        ROPE,
        vec![source],
        json!({"rope_strands": 1, "rope_spacing": 0.}),
        vec![Input::Enter],
    );
    let bounds = mesh_of(&rope.create[0]).bbox();
    assert!((bounds[0][0] - 2.).abs() < 1e-5 && (bounds[1][0] - 12.).abs() < 1e-5);

    let fixture = run(
        MILL_AREA,
        vec![],
        json!({"mla_mode":"fixture_outline","mla_fixture_x":33.,"mla_fixture_y":21.}),
        vec![Input::Enter],
    );
    assert_eq!(fixture.create.len(), 1);
    let Geo::Polyline {
        points,
        closed: true,
    } = &fixture.create[0]
    else {
        panic!()
    };
    assert_eq!(points.len(), 4);
    assert_eq!(dist(points[0], points[1]), 33.);
    assert_eq!(dist(points[1], points[2]), 21.);

    let circle = curve(
        (0..64)
            .map(|i| {
                let a = TAU * i as f64 / 64.;
                [5. + 7. * a.cos(), 4. + 7. * a.sin(), 2.]
            })
            .collect(),
        true,
    );
    let spiral = run(
        NAUTILUS,
        vec![circle.clone()],
        json!({"nau_mode":"auto", "nau_radius":10., "nau_chambers":0}),
        vec![Input::Enter],
    );
    let Geo::Polyline { points, .. } = &spiral.create[0] else {
        panic!()
    };
    assert!(dist(points[0], [12., 4., 2.]) < 1e-7);

    let mut tilted = circle;
    tilted.exact = Some(Geo::Circle {
        center: [1., 2., 3.],
        x: [1., 0., 0.],
        y: [0., 0., 1.],
        radius: 8.,
    });
    let spiral = run(
        NAUTILUS,
        vec![tilted],
        json!({"nau_rotation":90.}),
        vec![Input::Enter],
    );
    for (i, geo) in spiral.create.iter().enumerate() {
        let Geo::Polyline { points, .. } = geo else {
            panic!()
        };
        if i == 0 {
            assert!(dist(points[0], [1., 2., 11.]) < 1e-7);
        }
        assert!(points.iter().all(|p| (p[1] - 2.).abs() < 1e-7));
    }
}

#[test]
fn manual_jump_ring_profiles_preserve_outside_size() {
    for profile in ["round", "square", "half_round"] {
        let jump = run(
            JUMP,
            vec![],
            json!({
                "jr_rail_height":8., "jr_rail_width":8., "jr_shape":"outside",
                "jr_profile":profile, "jr_wire":1.2, "jr_width":0.6
            }),
            vec![Input::Enter],
        );
        let mesh = mesh_of(&jump.create[0]);
        let bounds = mesh.bbox();
        assert!(mesh.is_closed());
        assert!(
            (bounds[1][0] - bounds[0][0] - 8.).abs() < 1e-6,
            "{profile}: {bounds:?}"
        );
        assert!((bounds[1][2] - bounds[0][2] - 0.6).abs() < 1e-6);
    }
}

fn bbox(m: &Mesh) -> [Vec3; 2] {
    let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
    for v in &m.vertices {
        for i in 0..3 {
            b[0][i] = b[0][i].min(v[i]);
            b[1][i] = b[1][i].max(v[i]);
        }
    }
    b
}

fn closed_outward(m: &Mesh, what: &str) {
    assert!(!m.triangles.is_empty(), "{what}: empty");
    assert!(lamynus_addon_geom::shapes::boundary_loops(m).is_empty(), "{what}: open edges");
    let v: f64 = m
        .triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
            lamynus_addon_abi::session::dot(a, lamynus_addon_abi::session::cross(b, c)) / 6.0
        })
        .sum();
    assert!(v > 0.0, "{what}: inside out ({v})");
}

fn pieces(m: &Mesh) -> usize {
    let mut parent: Vec<usize> = (0..m.vertices.len()).collect();
    fn find(p: &mut Vec<usize>, i: usize) -> usize {
        let mut i = i;
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for t in &m.triangles {
        let a = find(&mut parent, t[0] as usize);
        for &v in &t[1..] {
            let b = find(&mut parent, v as usize);
            parent[b] = a;
        }
    }
    let used: std::collections::BTreeSet<usize> = m.triangles.iter().flat_map(|t| t.iter().map(|v| *v as usize)).collect();
    used.into_iter().map(|v| find(&mut parent, v)).collect::<std::collections::BTreeSet<_>>().len()
}

fn seg_tri_hit(p0: Vec3, p1: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let eps = 1e-7;
    let d = sub(p1, p0);
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let inv = 1.0 / det;
    let s = sub(p0, a);
    let u = inv * dot(s, h);
    if u < eps || u > 1.0 - eps {
        return false;
    }
    let q = cross(s, e1);
    let v = inv * dot(d, q);
    if v < eps || u + v > 1.0 - eps {
        return false;
    }
    let t = inv * dot(e2, q);
    t > eps && t < 1.0 - eps
}

fn self_intersections(m: &Mesh) -> usize {
    let cell = 1.2;
    let mut grid: std::collections::HashMap<(i32, i32, i32), Vec<usize>> =
        std::collections::HashMap::new();
    let mut boxes: Vec<[Vec3; 2]> = Vec::with_capacity(m.triangles.len());
    for (idx, t) in m.triangles.iter().enumerate() {
        let (p0, p1, p2) = (
            m.vertices[t[0] as usize],
            m.vertices[t[1] as usize],
            m.vertices[t[2] as usize],
        );
        let lo = [
            p0[0].min(p1[0]).min(p2[0]),
            p0[1].min(p1[1]).min(p2[1]),
            p0[2].min(p1[2]).min(p2[2]),
        ];
        let hi = [
            p0[0].max(p1[0]).max(p2[0]),
            p0[1].max(p1[1]).max(p2[1]),
            p0[2].max(p1[2]).max(p2[2]),
        ];
        boxes.push([lo, hi]);
        for ix in (lo[0] / cell).floor() as i32..=(hi[0] / cell).floor() as i32 {
            for iy in (lo[1] / cell).floor() as i32..=(hi[1] / cell).floor() as i32 {
                for iz in (lo[2] / cell).floor() as i32..=(hi[2] / cell).floor() as i32 {
                    grid.entry((ix, iy, iz)).or_default().push(idx);
                }
            }
        }
    }
    let mut checked = std::collections::HashSet::<(usize, usize)>::new();
    let mut hits = 0usize;
    for bucket in grid.values() {
        for ai in 0..bucket.len() {
            let i = bucket[ai];
            let t1 = m.triangles[i];
            let b1 = boxes[i];
            for &j in &bucket[(ai + 1)..] {
                let pair = if i < j { (i, j) } else { (j, i) };
                if !checked.insert(pair) {
                    continue;
                }
                let t2 = m.triangles[j];
                if t1[0] == t2[0]
                    || t1[0] == t2[1]
                    || t1[0] == t2[2]
                    || t1[1] == t2[0]
                    || t1[1] == t2[1]
                    || t1[1] == t2[2]
                    || t1[2] == t2[0]
                    || t1[2] == t2[1]
                    || t1[2] == t2[2]
                {
                    continue;
                }
                let b2 = boxes[j];
                if b1[1][0] < b2[0][0]
                    || b2[1][0] < b1[0][0]
                    || b1[1][1] < b2[0][1]
                    || b2[1][1] < b1[0][1]
                    || b1[1][2] < b2[0][2]
                    || b2[1][2] < b1[0][2]
                {
                    continue;
                }
                let (a0, a1, a2) = (
                    m.vertices[t1[0] as usize],
                    m.vertices[t1[1] as usize],
                    m.vertices[t1[2] as usize],
                );
                let (c0, c1, c2) = (
                    m.vertices[t2[0] as usize],
                    m.vertices[t2[1] as usize],
                    m.vertices[t2[2] as usize],
                );
                if seg_tri_hit(a0, a1, c0, c1, c2)
                    || seg_tri_hit(a1, a2, c0, c1, c2)
                    || seg_tri_hit(a2, a0, c0, c1, c2)
                    || seg_tri_hit(c0, c1, a0, a1, a2)
                    || seg_tri_hit(c1, c2, a0, a1, a2)
                    || seg_tri_hit(c2, c0, a0, a1, a2)
                {
                    hits += 1;
                }
            }
        }
    }
    hits
}

#[test]
fn bail_sizes_follow_the_panel_and_sit_on_the_pendant() {
    // Height is the overall height, Depth the opening inside the wire.
    let r = run(BAIL_CREATOR, vec![], json!({"bl_height": 10.0, "bl_depth": 4.0, "bl_thickness": 1.0}), vec![Input::Enter]);
    let m = mesh_of(&r.create[0]);
    closed_outward(&m, "bail");
    let [lo, hi] = bbox(&m);
    assert!((hi[2] - lo[2] - 10.0).abs() < 0.2, "height {}", hi[2] - lo[2]);
    assert!((hi[1] - lo[1] - 6.0).abs() < 0.3, "depth over the wire {}", hi[1] - lo[1]);
    // On a selected pendant: half a wire into its top so the two join.
    let mut p = curve(vec![[0.0; 3], [1.0, 0.0, 0.0]], false);
    p.kind = "mesh".into();
    p.bbox = [[-5.0, -5.0, 0.0], [5.0, 5.0, 3.0]];
    let r = run(BAIL_CREATOR, vec![p], json!({"bl_thickness": 1.0}), vec![Input::Enter]);
    let [lo, _] = bbox(&mesh_of(&r.create[0]));
    assert!((lo[2] - 2.5).abs() < 0.2, "bail bottom at {}", lo[2]);
    for st in ["pear", "rabbit", "hidden", "v", "oval"] {
        for pr in ["half_round", "flat", "comfort", "knife", "round"] {
            let r = run(BAIL_CREATOR, vec![], json!({"bl_style": st, "bl_profile": pr}), vec![Input::Enter]);
            closed_outward(&mesh_of(&r.create[0]), &format!("{st} {pr}"));
        }
    }
}

#[test]
fn bail_styles_keep_their_wire_without_self_intersections() {
    // B12: Bail pear, rabbit, hidden, v, oval defaults have 0 SI AND numerically keep full 1.10 mm wire!
    let parse_wire_mm = |msg: &str| -> f64 {
        msg.split("wire ")
            .nth(1)
            .and_then(|s| s.split_whitespace().next())
            .and_then(|num| num.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    for st in ["pear", "rabbit", "hidden", "v", "oval"] {
        let r = run(BAIL_CREATOR, vec![], json!({"bl_style": st}), vec![Input::Enter]);
        let m = mesh_of(&r.create[0]);
        closed_outward(&m, &format!("bail {st}"));
        assert_eq!(self_intersections(&m), 0, "bail {st} must have 0 SI");
        let msg = r.messages.join(" ");
        let wire_mm = parse_wire_mm(&msg);
        assert!(
            (wire_mm - 1.1).abs() < 0.02,
            "default bail {st} must keep 1.10 mm wire, got {wire_mm} mm ({msg})"
        );
    }
    // Extreme bail height=40 keeps wire >= 0.30 mm and explicitly reports reduction.
    let r_b40 = run(BAIL_CREATOR, vec![], json!({"bl_style": "pear", "bl_height": 40.0}), vec![Input::Enter]);
    let m_b40 = mesh_of(&r_b40.create[0]);
    closed_outward(&m_b40, "bail pear h=40");
    assert_eq!(self_intersections(&m_b40), 0);
    let msg_b40 = r_b40.messages.join(" ");
    let w_b40 = parse_wire_mm(&msg_b40);
    assert!(w_b40 >= 0.30, "extreme bail wire must stay >= 0.30 mm, got {w_b40} ({msg_b40})");
}

#[test]
fn gallery_wraps_the_drawn_region_onto_the_ring_with_holes_inside() {
    // A rounded rectangle drawn in Top, over a size 7 ring (axis Y): preview, then the plate.
    let mut pts = Vec::new();
    for k in 0..48 {
        let t = k as f64 / 48.0 * std::f64::consts::TAU;
        let (c, s) = (t.cos(), t.sin());
        pts.push([4.5 * c.signum() * c.abs().powf(0.5), 3.0 * s.signum() * s.abs().powf(0.5), 0.0]);
    }
    let region = curve(pts, true);
    let r_in = inner_diameter("us", 7.0) / 2.0;
    let e = event(GALLERY, Input::Start, vec![region.clone()], json!({}));
    let r = Builders::step(&e).unwrap();
    assert!(r.error.is_none() && !r.preview.is_empty(), "preview on start: {:?} {}", r.error, r.prompt);
    for (dir, lo, hi) in [("outward", r_in, r_in + 0.8), ("inward", r_in - 0.8, r_in)] {
        for pat in ["circle", "heart", "hexagon", "none"] {
            let r = run(GALLERY, vec![region.clone()], json!({"gl_direction": dir, "gl_pattern": pat}), vec![Input::Enter]);
            assert_eq!(r.create.len(), 1, "{dir} {pat}");
            let Geo::Brep { solid, .. } = &r.create[0] else { panic!("{dir} {pat}: not a B-rep") };
            assert!(*solid);
            let m = mesh_of(&r.create[0]);
            closed_outward(&m, &format!("gallery {dir} {pat}"));
            for v in &m.vertices {
                let rr = (v[0] * v[0] + v[2] * v[2]).sqrt();
                assert!(rr > lo - 1e-3 && rr < hi + 1e-3, "{dir} {pat}: radius {rr} not in {lo}..{hi}");
                assert!(v[1].abs() < 3.0 + 1e-3, "{dir} {pat}: y {} past the region", v[1]);
            }
            if pat != "none" {
                assert!(pieces(&m) == 1, "{dir} {pat}: one plate");
                let msg = r.messages.join(" "); assert!(msg.contains("hole") && !msg.contains(": 0 "), "{dir} {pat}: {msg}"); eprintln!("{msg}");
            }
        }
    }
    // Nothing selected: a clear message, never a silent Enter.
    let e = event(GALLERY, Input::Enter, vec![], json!({}));
    let r = Builders::step(&e).unwrap();
    assert!(!r.done || !r.create.is_empty());
}
