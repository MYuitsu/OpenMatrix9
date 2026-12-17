// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use om9_addon_abi::session::Plane;
use om9_addon_geom::mesh::cuboid;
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
    let mut r = Tools::step(&e).unwrap();
    for i in inputs {
        e.state = r.state.clone();
        e.input = i;
        r = Tools::step(&e).unwrap();
        assert!(r.error.is_none(), "{command}: {:?} ({})", r.error, r.prompt);
    }
    assert!(r.done, "{command}: {}", r.prompt);
    r
}

fn pt(p: Vec3) -> Input {
    Input::Point { point: p }
}

fn curve(id: &str, points: Vec<Vec3>, closed: bool) -> Selected {
    Selected {
        id: id.into(),
        kind: "curve".into(),
        name: id.into(),
        bbox: [[0.0; 3], [1.0; 3]],
        points,
        closed,
        ..Default::default()
    }
}

fn rail_sel(r: f64) -> Selected {
    let g = rail_circle(r);
    let mut s = curve("rail", nurbs::samples(&g, 128), true);
    s.points.pop();
    s.exact = Some(g);
    s
}

fn solid(id: &str, m: Mesh) -> Selected {
    Selected {
        id: id.into(),
        kind: "mesh".into(),
        name: id.into(),
        bbox: m.bbox(),
        mesh: Some(sel_mesh(&m)),
        ..Default::default()
    }
}

fn mesh_of(g: &Geo) -> Mesh {
    match g {
        Geo::Mesh {
            vertices,
            triangles,
            ..
        } => Mesh {
            vertices: vertices.clone(),
            triangles: triangles.clone(),
        },
        g => panic!("{g:?}"),
    }
}

#[test]
fn ring_rail_profiles_and_outside_rail() {
    let r = run(
        RING_RAIL,
        vec![],
        json!({"rr_size_system": "us", "rr_ring_size": 7}),
        vec![Input::Enter],
    );
    let p = nurbs::samples(&r.create[0], 64);
    assert!(
        p.iter()
            .all(|q| (norm(*q) - 17.32 / 2.0).abs() < 1e-6 && q[1].abs() < 1e-12),
        "in the Front view"
    );
    assert!(
        dist(p[0], [0.0, 0.0, 17.32 / 2.0]) < 1e-6,
        "starts at the top"
    );
    let r = run(
        PROFILE_PLACER,
        vec![rail_sel(8.0)],
        json!({}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(), 4);
    // The top profile stands on the rail's top.
    if let Geo::Polyline { points, .. } = &r.create[0] {
        assert!(
            points
                .iter()
                .all(|q| q[2] >= 8.0 - 1e-9 && q[0].abs() < 1e-9)
        );
    }
    let r = run(
        OUTSIDE_RAIL,
        vec![rail_sel(8.0)],
        json!({"orr_top": 3.0, "orr_side": 2.0, "orr_bottom": 1.5}),
        vec![Input::Enter],
    );
    let p = nurbs::samples(&r.create[0], 400);
    let top = p.iter().map(|q| q[2]).fold(f64::MIN, f64::max);
    let bottom = p.iter().map(|q| q[2]).fold(f64::MAX, f64::min);
    assert!(
        (top - 11.0).abs() < 0.05 && (bottom + 9.5).abs() < 0.05,
        "{top} {bottom}"
    );
}

#[test]
fn custom_rail_follows_the_top_view_shape() {
    // A bypass: y = x / 4 across the ring.
    let shape = curve(
        "s",
        (0..=40)
            .map(|k| {
                let x = -10.0 + k as f64 * 0.5;
                [x, x / 4.0, 0.0]
            })
            .collect(),
        false,
    );
    let r = run(
        CUSTOM_RAIL,
        vec![rail_sel(8.0), shape],
        json!({}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(),2);
    for q in nurbs::samples(&r.create[0], 50) {
        assert!((q[1] - q[0] / 4.0).abs() < 0.05, "{q:?}");
    }
}

#[test]
fn four_rail_profile_passes_through_four_curves() {
    let line = |id: &str, y: f64, z: f64| curve(id, vec![[-10.0, y, z], [10.0, y, z]], false);
    let sel = vec![
        line("a", 2.0, 0.0),
        line("b", -2.0, 0.0),
        line("c", 2.0, 3.0),
        line("d", -2.0, 3.0),
    ];
    let r = run(
        FOUR_PROFILE,
        sel,
        json!({}),
        vec![pt([0.0, -5.0, 0.0]), pt([0.0, 5.0, 0.0])],
    );
    let p = nurbs::samples(&r.create[0], 100);
    assert!(
        p.iter().all(|q| q[0].abs() < 1e-9),
        "the profile lies in the line's plane (x = 0)"
    );
}

#[test]
fn weights_and_resizer() {
    let cube = solid("c", cuboid([0.0; 3], [10.0, 10.0, 10.0]));
    let e = event(METAL_WEIGHTS, Input::Enter, vec![cube], json!({}));
    let r = Tools::step(&e).unwrap();
    assert!(r.error.as_deref().unwrap_or_default().contains("source-based"));
    assert!(r.messages.is_empty());
    // A ring band resized from 7 to 9 keeps its thickness.
    let band = solid(
        "b",
        mesh::torus(8.66, 1.0, 64, 16).placed(&Frame::new(
            [0.0; 3],
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        )),
    );
    let from = inner_diameter("us", 7.0) / 2.0;
    let to = inner_diameter("us", 9.0) / 2.0;
    let m = resized_ring(band.mesh.as_ref().unwrap(), from, to);
    let inner = m
        .vertices
        .iter()
        .map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt())
        .fold(f64::MAX, f64::min);
    assert!((inner - (7.66 + to - from)).abs() < 0.01, "{inner}");
    let r = run(
        RESIZE,
        vec![rail_sel(from),band],
        json!({"rs_sizes": "6, 8, 10"}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(), 3);
}

#[test]
fn metal_weights_never_reports_display_mesh_mass_without_host_source_service() {
    let closed = cuboid([0.0; 3], [10.0, 10.0, 10.0]);
    let mut open = closed.clone();
    open.triangles.truncate(10);
    for mesh in [closed, open] {
        let selection = vec![solid("mesh", mesh)];
        let start = Tools::step(&event(METAL_WEIGHTS, Input::Start, selection.clone(), json!({}))).unwrap();
        assert!(start.messages.is_empty());
        let reply = Tools::step(&event(METAL_WEIGHTS, Input::Enter, selection, json!({}))).unwrap();
        assert!(reply.error.is_some());
        assert!(reply.messages.is_empty());
        assert!(!reply.done);
    }
}

#[test]
fn smart_targets_blend() {
    let r = run(
        SMART_TARGET,
        vec![],
        json!({}),
        vec![pt([0.0; 3]), pt([1.0, 0.0, 0.0])],
    );
    assert_eq!(r.create.len(), 2);
    let t1 = curve("t1", vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]], false);
    let t2 = curve("t2", vec![[10.0, 9.0, 0.0], [10.0, 11.0, 0.0]], false);
    let r = run(SMART_BLEND, vec![t1, t2], json!({}), vec![Input::Enter]);
    let p = nurbs::samples(&r.create[0], 100);
    assert!(dist(p[0], [0.0; 3]) < 1e-9 && dist(*p.last().unwrap(), [10.0, 10.0, 0.0]) < 1e-9);
    assert!(dot(unit(sub(p[1], p[0])), [1.0, 0.0, 0.0]) > 0.99);
}

#[test]
fn join_history_requires_host_and_never_consumes_parents() {
    let a = curve("a", vec![[0.0; 3], [1.0, 0.0, 0.0]], false);
    let b = curve("b", vec![[2.0, 0.0, 0.0], [1.0, 0.0, 0.0]], false);
    let reply = Tools::step(&event(JOIN_HISTORY, Input::Enter, vec![a.clone(), b], json!({}))).unwrap();
    assert!(reply.error.is_some());
    assert!(reply.create.is_empty() && reply.delete.is_empty() && reply.replace.is_empty());

    let disjoint = curve("c", vec![[5.0, 0.0, 0.0], [6.0, 0.0, 0.0]], false);
    let mut e2 = event(JOIN_HISTORY, Input::Start, vec![a, disjoint], json!({}));
    let first2 = Tools::step(&e2).unwrap();
    e2.state = first2.state;
    e2.input = Input::Enter;
    let reply2 = Tools::step(&e2).unwrap();
    assert!(reply2.error.is_some());
    assert!(!reply2.done);
    assert!(reply2.create.is_empty());
    assert!(reply2.delete.is_empty());
}

#[test]
fn image_trace_finds_a_dark_square() {
    let dir = std::env::temp_dir().join(format!("om9-trace-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sq.pgm");
    let (w, h) = (20usize, 20usize);
    let mut bytes = format!("P5\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            bytes.push(if (5..15).contains(&x) && (5..15).contains(&y) {
                0
            } else {
                255
            });
        }
    }
    std::fs::write(&file, &bytes).unwrap();
    let img = read_image(&file).unwrap();
    let loops = trace(&img, 0.5);
    assert_eq!(loops.len(), 1);
    assert!(loops[0].1);
    let r = run(
        IMAGE_TRACE,
        vec![],
        json!({"it_file": file.to_string_lossy(), "it_width": 20.0, "it_smooth": false}),
        vec![pt([0.0; 3])],
    );
    assert_eq!(r.create.len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn checker_repair_and_reducer() {
    let mut open = cuboid([0.0; 3], [2.0, 2.0, 2.0]);
    open.triangles.truncate(10);
    let r = run(
        OBJECT_CHECKER,
        vec![solid("o", open.clone())],
        json!({}),
        vec![Input::Enter],
    );
    assert!(
        r.messages.iter().any(|m| m.contains("PROBLEM")),
        "{:?}",
        r.messages
    );
    let r = run(
        MESH_REPAIR,
        vec![solid("o", open)],
        json!({}),
        vec![Input::Enter],
    );
    assert!(r.delete.is_empty() && r.replace.is_empty());
    let m = mesh_of(&r.create[0]);
    assert!(m.is_closed(), "repaired");
    let ball = solid("s", mesh::sphere(5.0, 64));
    let n0 = ball.mesh.as_ref().unwrap().triangles.len();
    let r = run(
        MESH_REDUCER,
        vec![ball],
        json!({"mred_percent": 25}),
        vec![Input::Enter],
    );
    assert!(r.replace.is_empty() && r.delete.is_empty());
    let n1 = mesh_of(&r.create[0]).triangles.len();
    assert!(n1 < n0 / 2 && n1 > n0 / 10, "{n0} → {n1}");
}

#[test]
fn inset_pullback_and_printing() {
    let block = solid("b", cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 3.0]));
    let sq = curve(
        "q",
        vec![
            [-2.0, -2.0, 3.0],
            [2.0, -2.0, 3.0],
            [2.0, 2.0, 3.0],
            [-2.0, 2.0, 3.0],
        ],
        true,
    );
    let r = run(
        SURFACE_INSET,
        vec![block.clone(), sq],
        json!({"si_mode":"pocket","si_depth": 1.0}),
        vec![Input::Enter],
    );
    let m = mesh_of(&r.replace[0].geo);
    assert!((m.volume() - (300.0 - 16.0)).abs() < 1e-6, "{}", m.volume());
    // Pull a flat curve onto the block's top.
    let flat = curve(
        "f",
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 1.0, 0.0]],
        false,
    );
    let mut e = event(SURFACE_PULLBACK, Input::Enter, vec![flat], json!({}));
    let r = Tools::step(&e).unwrap();
    e.state = r.state;
    e.selection = vec![block.clone()];
    let r = Tools::step(&e).unwrap();
    assert!(r.done);
    assert!(
        nurbs::samples(&r.create[0], 10)
            .iter()
            .all(|q| (q[2] - 3.0).abs() < 1e-6)
    );
    let r = run(PRINTING, vec![block.clone()], json!({"pr_support_type": "ring_sprue"}), vec![Input::Enter]);
    assert_eq!(r.create.len(), 4);
    let r_auto = run(PRINTING, vec![block], json!({}), vec![Input::Enter]);
    assert!(r_auto.create.len() >= 2, "auto supports + base");
}

#[test]
fn curve_tools_and_libraries() {
    let line = curve("l", (0..=20).map(|k| [k as f64, 0.0, 0.0]).collect(), false);
    let p = bent(&line.points, 0.5, 0.5, PI / 2.0, [0.0, 0.0, 1.0]);
    assert!(
        dist(*p.last().unwrap(), [10.0, 10.0, 0.0]) < 1e-9,
        "{:?}",
        p.last()
    );
    let r = run(
        CURVE_TRANSFORM,
        vec![line.clone()],
        json!({"ct_hold": 50, "ct_bend": 50, "ct_angle": 90}),
        vec![Input::Enter],
    );
    assert_eq!(r.replace.len(), 1);
    let other = curve("m", (0..=20).map(|k| [k as f64, 4.0, 0.0]).collect(), false);
    let r = run(
        CENTER_LINE,
        vec![line, other],
        json!({"cl_mean_only":true}),
        vec![Input::Enter],
    );
    assert!(
        nurbs::samples(&r.create[0], 10)
            .iter()
            .all(|q| (q[1] - 2.0).abs() < 1e-9)
    );
    for kind in [
        "post",
        "bail",
        "jump_ring",
        "clutch",
        "clasp",
        "peg_head",
        "basket",
        "cup",
    ] {
        let m = finding(kind, 6.0);
        assert!(!m.triangles.is_empty() && m.volume() > 0.0, "{kind}");
    }
    let r = run(
        FINDINGS_LIBRARY,
        vec![],
        json!({"lib_finding": "bail","lib_procedural":true}),
        vec![pt([0.0; 3])],
    );
    assert_eq!(r.create.len(), 1);
    let sq = vec![
        curve(
            "a",
            vec![[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]],
            true,
        ),
        curve(
            "b",
            vec![
                [1.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [3.0, 2.0, 0.0],
                [1.0, 2.0, 0.0],
            ],
            true,
        ),
    ];
    let r = run(PROFILE_MERGE, sq, json!({}), vec![Input::Enter]);
    assert_eq!(r.create.len(), 1);
    let ring = curve(
        "p",
        (0..32)
            .map(|k| {
                let a = TAU * k as f64 / 32.0;
                [a.cos(), a.sin(), 0.0]
            })
            .collect(),
        true,
    );
    let r = run(PROFILE_END_CAP, vec![ring], json!({}), vec![Input::Enter]);
    assert!(matches!(r.create[0], Geo::Surface { .. }));
}

#[test]
fn every_command_starts() {
    for c in Tools::SESSION_COMMANDS {
        let r = Tools::step(&event(c, Input::Start, vec![], json!({}))).unwrap();
        assert!(!r.done && !r.prompt.is_empty(), "{c}");
    }
}

#[test]
fn object_checker_brep_and_join_curves() {
    // Closed B-Rep solid should pass ObjectChecker even without a raw mesh.
    let brep_solid = Selected {
        id: "solid_box".into(),
        kind: "brep".into(),
        name: "Box".into(),
        exact: Some(Geo::Brep {
            faces: vec![],
            solid: true,
            display: None,
        }),
        mesh: Some(om9_addon_abi::session::SelectedMesh {
            vertices: vec![[0., 0., 0.], [2., 0., 0.], [0., 2., 0.], [0., 0., 2.]],
            triangles: vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
        }),
        ..Default::default()
    };
    let ok = run(OBJECT_CHECKER, vec![brep_solid], json!({}), vec![Input::Enter]);
    assert!(ok.messages.iter().any(|m| m.contains("OK — closed B-Rep solid")));
    assert!(ok.messages.iter().any(|m| m.contains("0 of 1 objects need repair")));

    // Open B-Rep polysurface must be flagged as a problem.
    let open_brep = Selected {
        id: "open_srf".into(),
        kind: "brep".into(),
        name: "OpenBox".into(),
        exact: Some(Geo::Brep {
            faces: vec![],
            solid: false,
            display: None,
        }),
        ..Default::default()
    };
    let bad = run(OBJECT_CHECKER, vec![open_brep], json!({}), vec![Input::Enter]);
    assert!(bad.messages.iter().any(|m| m.contains("PROBLEM — open B-Rep")));

    // JoinHistory chains two meeting curves cleanly.
    let c1 = Selected {
        id: "c1".into(),
        kind: "curve".into(),
        points: vec![[0., 0., 0.], [5., 0., 0.]],
        ..Default::default()
    };
    let c2 = Selected {
        id: "c2".into(),
        kind: "curve".into(),
        points: vec![[5., 0., 0.], [5., 5., 0.]],
        ..Default::default()
    };
    let j = Tools::step(&event(JOIN_HISTORY, Input::Enter, vec![c1,c2], json!({}))).unwrap();
    assert!(j.delete.is_empty() && j.create.is_empty());
}

#[test]
fn resizer_protects_head_and_prongs_across_sizes() {
    let from = inner_diameter("us", 7.0) / 2.0;
    let to = inner_diameter("us", 9.0) / 2.0;
    // Construct a mesh with 4 prong vertices inside the top protected zone (+Z, |theta| < 20 deg)
    // and shank vertices at the bottom (-Z).
    let prong_a = [-1.5, 1.5, from + 2.5];
    let prong_b = [1.5, 1.5, from + 2.5];
    let prong_c = [1.5, -1.5, from + 2.5];
    let prong_d = [-1.5, -1.5, from + 2.5];
    let shank_bot = [0.0, 0.0, -from - 1.5];
    let sm = SelectedMesh {
        vertices: vec![prong_a, prong_b, prong_c, prong_d, shank_bot],
        triangles: vec![[0, 1, 2], [0, 2, 3], [0, 3, 4]],
    };
    let opts = ResizeOptions {
        protect_head: true,
        left_angle_deg: 35.0,
        right_angle_deg: 35.0,
        transition_deg: 25.0,
    };
    let out = resized_ring_protected(&sm, from, to, &opts);
    // Prong-to-prong spacing must be 100% preserved (zero distortion).
    let d_before = dist(prong_a, prong_b);
    let d_after = dist(out.vertices[0], out.vertices[1]);
    assert!((d_before - d_after).abs() < 1e-9, "{d_before} vs {d_after}");
    let d_diag_before = dist(prong_a, prong_c);
    let d_diag_after = dist(out.vertices[0], out.vertices[2]);
    assert!((d_diag_before - d_diag_after).abs() < 1e-9);
    // Bottom shank moves outward radially by (to - from).
    assert!((out.vertices[4][2] - (shank_bot[2] - (to - from))).abs() < 1e-9);

    // VNM system uses exact inner diameter in mm, and Ring Rail in selection is auto-detected.
    assert!((inner_diameter("vnm", 18.0) - 18.0).abs() < 1e-9);
    let r = run(
        RESIZE,
        vec![rail_sel(8.5), solid("ring", cuboid([-2.0, -2.0, -9.5], [2.0, 2.0, 9.5]))],
        json!({"rs_size_system": "vnm", "rs_sizes": "18, 20"}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(), 2);
}

#[test]
fn mesh_repair_fuses_overlapping_parts_and_respects_resolution() {
    let shank = solid("shank", cuboid([-4.0, -1.5, -1.5], [4.0, 1.5, 1.5]));
    let prong_l = solid("prong_l", cuboid([-1.5, -0.8, 0.5], [-0.3, 0.8, 4.0]));
    let prong_r = solid("prong_r", cuboid([0.3, -0.8, 0.5], [1.5, 0.8, 4.0]));

    let fast = run(
        MESH_REPAIR,
        vec![shank.clone(), prong_l.clone(), prong_r.clone()],
        json!({"mr_mode": "auto", "mr_preset": "fast", "mr_delete_input": true}),
        vec![Input::Enter],
    );
    assert_eq!(fast.create.len(), 1, "multiple overlapping parts must fuse into 1 mesh");
    assert_eq!(fast.delete.len(), 3, "delete_input removes source parts");
    let m_fast = mesh_of(&fast.create[0]);
    assert!(m_fast.is_closed(), "fused mesh must be watertight");
    assert_eq!(m_fast.open_and_nonmanifold_edges(), (0, 0));
    assert!(m_fast.volume() > 24.0);

    let fine = run(
        MESH_REPAIR,
        vec![shank, prong_l, prong_r],
        json!({"mr_mode": "voxel_union", "mr_preset": "custom", "mr_resolution": 0.08}),
        vec![Input::Enter],
    );
    let m_fine = mesh_of(&fine.create[0]);
    assert!(m_fine.is_closed());
    assert!(m_fine.triangles.len() > m_fast.triangles.len());
}

#[test]
fn printing_auto_supports_tree_outline_manual_click_and_auto_repair() {
    // Two overlapping blocks raised above Z=0 with downward overhangs.
    let body_a = solid("a", cuboid([-4.0, -2.0, 2.0], [2.0, 2.0, 5.0]));
    let body_b = solid("b", cuboid([0.0, -1.5, 3.0], [4.0, 1.5, 6.0]));

    // Default tapered BelSupport auto-supports + click to add manual support + Mirror X + Auto-Repair.
    let mut e = event(
        PRINTING,
        Input::Start,
        vec![body_a.clone(), body_b.clone()],
        json!({
            "pr_support_type": "tapered",
            "pr_auto_supports": true,
            "pr_base_shape": "outline",
            "pr_mirror_x": true,
            "pr_auto_repair": true
        }),
    );
    let first = Tools::step(&e).unwrap();
    assert!(first.state["pr_health"]["overhang_faces"].as_u64().unwrap() > 0);
    assert_eq!(first.state["pr_health"]["ready"], false);

    // Click to place a manual support on body_b overhang.
    e.state = first.state;
    e.input = pt([2.5, 0.0, 3.0]);
    let clicked = Tools::step(&e).unwrap();
    assert_eq!(clicked.state["pr_health"]["manual_count"], 1);

    e.state = clicked.state;
    e.input = Input::Enter;
    let done = Tools::step(&e).unwrap();
    assert!(done.done);
    // Supports + outline base + 1 fused repaired solid.
    assert!(done.create.len() >= 4);
    assert!(done.delete.is_empty(), "printing never replaces the model with the print copy");
    for g in &done.create {
        let m = mesh_of(g);
        assert!(m.is_closed(), "every support, base and repaired solid must be watertight");
    }

    // Tree mode creates trunk + branches + base.
    let tree = run(
        PRINTING,
        vec![body_a],
        json!({"pr_support_type": "tree", "pr_base_shape": "oval"}),
        vec![Input::Enter],
    );
    assert!(tree.create.len() >= 3);
    for g in &tree.create {
        assert!(mesh_of(g).is_closed());
    }
}

#[test]
fn profile_placer_expanded_library_vch_and_free_place_mode() {
    assert_eq!(PROFILE_SHAPES.len(), 14);
    for &kind in PROFILE_SHAPES {
        let pts = profile_shape(kind, 4.0, 2.0);
        assert!(pts.len() >= 4, "{kind} too few points");
        let w_span = pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max)
            - pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        let h_max = pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        assert!(w_span > 2.5 && (h_max - 2.0).abs() < 1e-6, "{kind}: span={w_span} h={h_max}");
    }

    // Ring set mode emits 6 direct VCH handles on viewport.
    let start = Tools::step(&event(
        PROFILE_PLACER,
        Input::Start,
        vec![rail_sel(9.0)],
        json!({"pp_shape": "cathedral"}),
    ))
    .unwrap();
    let handles = start.state["builder_handles"].as_array().unwrap();
    assert_eq!(handles.len(), 6);

    // Free place mode: position on rail + mirror + stamped stations + 6 VCH handles.
    let free = Tools::step(&event(
        PROFILE_PLACER,
        Input::Start,
        vec![rail_sel(9.0)],
        json!({
            "pp_mode": "free_place",
            "pp_shape": "cushion",
            "pp_position": 45.0,
            "pp_mirror": true,
            "pp_added_stations": "180,3.0,1.6,d"
        }),
    ))
    .unwrap();
    assert_eq!(free.preview.len(), 3, "active + mirror + 1 added station");
    assert_eq!(free.state["builder_handles"].as_array().unwrap().len(), 6);
    let done = run(
        PROFILE_PLACER,
        vec![rail_sel(9.0)],
        json!({
            "pp_mode": "free_place",
            "pp_shape": "channel",
            "pp_position": 35.0,
            "pp_mirror": true,
            "pp_added_stations": "180,2.8,1.5,euro_shank"
        }),
        vec![Input::Enter],
    );
    assert_eq!(done.create.len(), 3);
}

#[test]
fn outside_rail_shapes_lock_and_vch_handles() {
    assert_eq!(OUTSIDE_RAIL_SHAPES.len(), 7);
    for &shape in OUTSIDE_RAIL_SHAPES {
        let pts = outside_rail_shape_points(shape, 8.0, 3.0, 1.8, 1.5, true, 64);
        assert_eq!(pts.len(), 64);
    }
    // Lock=false gently shifts side thickness (3/9 o'clock) when top/bottom differ from side.
    let locked = outside_rail_shape_points("smooth", 8.0, 4.0, 1.8, 1.8, true, 64);
    let unlocked = outside_rail_shape_points("smooth", 8.0, 4.0, 1.8, 1.8, false, 64);
    let side_r_locked = locked[16][0];
    let side_r_unlocked = unlocked[16][0];
    assert!((side_r_locked - 9.8).abs() < 1e-6);
    assert!(side_r_unlocked > side_r_locked + 0.05);

    let start = Tools::step(&event(
        OUTSIDE_RAIL,
        Input::Start,
        vec![rail_sel(8.5)],
        json!({"orr_shape": "cathedral", "orr_top": 3.5}),
    ))
    .unwrap();
    assert_eq!(start.state["builder_handles"].as_array().unwrap().len(), 4);
}

#[test]
fn custom_rail_reference_guides_rotate_split_and_advanced_outside_side() {
    let top_shape = curve(
        "top",
        (0..=40).map(|k| { let x = -10.0 + k as f64 * 0.5; [x, x / 5.0 + 1.0, 0.0] }).collect(),
        false,
    );
    let side_shape = curve(
        "side",
        (0..=20).map(|k| { let z = -10.0 + k as f64; [0.0, 0.5 * (z / 10.0).cos(), z] }).collect(),
        false,
    );

    // Split halves + rotate 180 + reference guides + DeleteCurves.
    let preview = Tools::step(&event(
        CUSTOM_RAIL,
        Input::Start,
        vec![rail_sel(8.0), top_shape.clone()],
        json!({
            "cr_ring_size_ref": true,
            "cr_ring_width_ref": true,
            "cr_ring_width": 5.0,
            "cr_split_halves": true,
            "cr_rotate": true,
        }),
    ))
    .unwrap();
    // 2 halves + 2 rotated halves + 4 reference lines = 8 preview entities.
    assert_eq!(preview.preview.len(), 8);

    let done = run(
        CUSTOM_RAIL_ADVANCED,
        vec![rail_sel(8.0), rail_sel(10.5), top_shape, side_shape],
        json!({"cr_side_blend": 60.0, "cr_delete_curves": true}),
        vec![Input::Enter],
    );
    assert_eq!(done.create.len(), 2, "inner + outer custom rails");
    assert_eq!(done.delete.len(), 4, "DeleteCurves deletes all inputs");
}

#[test]
fn four_rail_profile_library_bbox_rotate_y_vch_and_sweep4() {
    let line = |id: &str, y: f64, z: f64| curve(id, vec![[-10.0, y, z], [10.0, y, z]], false);
    let rails = vec![
        line("a", 2.0, 0.0),
        line("b", -2.0, 0.0),
        line("c", 2.0, 3.0),
        line("d", -2.0, 3.0),
    ];

    let start = Tools::step(&event(
        FOUR_PROFILE,
        Input::Start,
        rails.clone(),
        json!({"frp_shape": "cathedral", "frp_rotate_y": 35.0, "frp_extra_positions": "25,75"}),
    ))
    .unwrap();
    assert_eq!(start.state["builder_handles"].as_array().unwrap().len(), 3);
    assert_eq!(start.state["frp_stations"], 3);

    // Every profile vertex fits strictly inside [-2, 2] x [0, 3] even when rolled 35°.
    for q in nurbs::samples(&start.preview[0], 64) {
        assert!(q[1].abs() <= 2.05 && q[2] >= -0.05 && q[2] <= 3.05, "{q:?}");
    }

    let sweep = run(
        FOUR_PROFILE,
        rails,
        json!({"frp_shape": "comfort", "frp_create_sweep": true}),
        vec![Input::Enter],
    );
    assert_eq!(sweep.create.len(), 2, "profile + Sweep 4 surface");
    let Geo::Surface { points, size, .. } = &sweep.create[1] else {panic!("NURBS required")};
    for row in points.chunks_exact(size[1]) {
        assert!(dist(row[0], row[size[1]-1]) < 1e-8);
    }
    assert!((points[0][0]+10.).abs()<1e-8 && (points.last().unwrap()[0]-10.).abs()<1e-8);
    assert!(sweep.delete.is_empty());
}

#[test]
fn surface_pullback_insert_bevel_and_cap_on_solid() {
    let block = solid("b", cuboid([-6.0, -6.0, 0.0], [6.0, 6.0, 4.0]));
    let orig_vol = mesh_of(&Geo::Mesh {
        name: "b".into(),
        vertices: block.mesh.as_ref().unwrap().vertices.clone(),
        triangles: block.mesh.as_ref().unwrap().triangles.clone(),
        meta: None,
        layer: None,
    })
    .volume();

    let loop_crv = curve(
        "shield",
        vec![
            [-2.0, -2.0, 4.0],
            [2.0, -2.0, 4.0],
            [2.0, 2.0, 4.0],
            [-2.0, 2.0, 4.0],
        ],
        true,
    );

    // Interactive preview + DropDepth VCH handle.
    let start = Tools::step(&event(
        SURFACE_PULLBACK,
        Input::Start,
        vec![block.clone(), loop_crv.clone()],
        json!({"sp_mode": "cap", "sp_drop_depth": 1.0, "sp_bevel_edge": true, "sp_extrude_distance": 4.0}),
    ))
    .unwrap();
    assert_eq!(start.state["builder_handles"].as_array().unwrap().len(), 1);

    // Insert + Bevel + Cap execution.
    let cap_run = run(
        SURFACE_PULLBACK,
        vec![block, loop_crv],
        json!({"sp_mode": "cap", "sp_drop_depth": 1.0, "sp_bevel_edge": true, "sp_extrude_distance": 4.0}),
        vec![Input::Enter],
    );
    assert_eq!(cap_run.replace.len(), 1, "replaces target solid");
    assert_eq!(cap_run.create.len(), 1, "creates Surface Pullback Cap");
    let carved = mesh_of(&cap_run.replace[0].geo);
    let cap = mesh_of(&cap_run.create[0]);
    let expected_cap = 37.0 / 3.0;
    assert!(
        carved.is_closed() && (carved.volume() - (orig_vol - expected_cap)).abs() < 1e-3,
        "carved closed={} vol={}",
        carved.is_closed(),
        carved.volume()
    );
    assert!(
        cap.is_closed() && (cap.volume() - expected_cap).abs() < 1e-3,
        "beveled cap closed={} vol={}",
        cap.is_closed(),
        cap.volume()
    );
}

#[test]
fn outside_all_shapes_use_placed_rail_and_exact_stations() {
    let mut rail = rail_sel(8.46);
    if let Some(Geo::Circle { center, x, y, .. }) = &mut rail.exact {
        *center = [4.,2.,-3.];
        *x = [0.,1.,0.];
        *y = [0.,0.,1.];
    }
    for shape in OUTSIDE_RAIL_SHAPES {
        let args = json!({"orr_shape":shape, "orr_top":2.48, "orr_side":2.03, "orr_bottom":1.85, "orr_lock":true});
        let preview = Tools::step(&event(OUTSIDE_RAIL, Input::Start, vec![rail.clone()], args.clone())).unwrap();
        let reply = run(OUTSIDE_RAIL, vec![rail.clone()], args, vec![Input::Enter]);
        let [Geo::Nurbs{points,..}] = reply.create.as_slice() else {panic!("{shape}")};
        let expected = [[4.,12.94,-3.],[4.,2.,7.49],[4.,-8.31,-3.],[4.,2.,-13.49]];
        for (i,p) in expected.into_iter().enumerate() {
            let handle: [f64;3] = serde_json::from_value(preview.state["builder_handles"][i]["pos"].clone()).unwrap();
            assert!(dist(handle,p)<1e-9 && dist(points[i*(points.len()-1)/4],p)<1e-9,"{shape} {i}");
        }
        assert_eq!(points.first(),points.last());
    }
}

#[test]
fn mesh_mapper_uses_both_guide_layouts_and_keeps_source() {
    let mesh = solid("original", cuboid([0., 0., 0.], [2., 2., 1.]));
    let line = |id: &str, a, b| curve(id, vec![a, b], false);
    for (mode, a, b) in [
        (
            "top_bottom",
            line("top", [0., 4., 2.], [8., 4., 2.]),
            line("bottom", [8., 0., 2.], [0., 0., 2.]),
        ),
        (
            "left_right",
            line("left", [0., 4., 2.], [0., 0., 2.]),
            line("right", [8., 0., 2.], [8., 4., 2.]),
        ),
    ] {
        for keep in [true, false] {
            let selection = vec![mesh.clone(), a.clone(), b.clone()];
            let opts = json!({"map_lines":mode,"map_maintain_z":keep,"mesh_delete_input":true});
            let start =
                Tools::step(&event(MESH, Input::Start, selection.clone(), opts.clone())).unwrap();
            let r = run(MESH, selection, opts, vec![Input::Enter]);
            assert_eq!(start.preview, r.create);
            assert!(r.replace.is_empty() && r.delete.is_empty());
            let m = mesh_of(&r.create[0]);
            assert_eq!(m.triangles, mesh.mesh.as_ref().unwrap().triangles);
            let height = if keep {
                1.
            } else if mode == "top_bottom" {
                2.
            } else {
                4.
            };
            assert_eq!(m.bbox(), [[0., 0., 2.], [8., 4., 2. + height]]);
        }
    }
    let invalid = Tools::step(&event(MESH, Input::Enter, vec![mesh.clone()], json!({}))).unwrap();
    assert!(invalid.error.is_some() && invalid.delete.is_empty());
    let converted = run(CONVERT_MESH, vec![mesh], json!({}), vec![Input::Enter]);
    assert_eq!(converted.create.len(), 1);
}

#[test]
fn center_line_projects_to_curved_nurbs_and_rejects_off_surface_guides() {
    let surface = om9_addon_geom::fit::surface_on_grid(
        &[
            vec![[0., -1., 0.], [0., 0., 1.], [0., 1., 0.]],
            vec![[4., -1., 0.], [4., 0., 1.], [4., 1., 0.]],
        ],
        [1, 2],
    )
    .unwrap();
    let guide = |id: &str, y, z| curve(id, vec![[0., y, z], [4., y, z]], false);
    let support = Selected {
        kind: "surface".into(),
        exact: Some(surface),
        ..Default::default()
    };
    let mut selection = vec![support, guide("a", -1., 0.), guide("b", 1., 0.)];
    selection[2].points.reverse();
    let r = run(
        CENTER_LINE,
        selection.clone(),
        json!({}),
        vec![Input::Enter],
    );
    for p in nurbs::samples(&r.create[0], 32) {
        assert!((p[2] - 0.5).abs() < 1e-5 && p[1].abs() < 1e-5, "{p:?}");
    }
    selection[2] = guide("off", 1., 0.1);
    let bad = Tools::step(&event(CENTER_LINE, Input::Enter, selection, json!({}))).unwrap();
    assert!(bad.error.is_some() && bad.create.is_empty());
}

#[test]
fn inset_wall_has_specified_length_and_seam_and_keeps_source() {
    let target = solid("block", cuboid([-2., -2., 0.], [2., 2., 2.]));
    let boundary = curve(
        "boundary",
        vec![[-1., -1., 2.], [1., -1., 2.], [1., 1., 2.], [-1., 1., 2.]],
        true,
    );
    for mode in ["sweep", "loft"] {
        let r = run(
            SURFACE_INSET,
            vec![target.clone(), boundary.clone()],
            json!({"si_surface":mode,"si_depth":0.7,"si_angle":15.}),
            vec![Input::Enter],
        );
        assert!(r.delete.is_empty() && r.replace.is_empty());
        let surf = nurbs::Srf::of(&r.create[0]).unwrap();
        let pt = |s, t| {
            if mode == "sweep" {
                surf.at_st(s, t)
            } else {
                surf.at_st(t, s)
            }
        };
        assert!(dist(pt(0., 0.), pt(1., 0.)) < 1e-8);
        assert!((dist(pt(0., 0.), pt(0., 1.)) - 0.7).abs() < 1e-8);
        assert!(pt(0., 1.)[2] < 2.);
    }
}

#[test]
fn reducer_never_consumes_a_brep_display_mesh() {
    let mut s = solid("source", cuboid([0.; 3], [1.; 3]));
    s.kind = "brep".into();
    let r = Tools::step(&event(
        MESH_REDUCER,
        Input::Enter,
        vec![s],
        json!({"mred_delete":true}),
    ))
    .unwrap();
    assert!(r.error.is_some() && r.delete.is_empty() && r.replace.is_empty());
}

#[test]
fn profile_placer_z_offset_moves_the_section_along_the_tangent() {
    let place = |z: f64| {
        let r = run(
            PROFILE_PLACER,
            vec![rail_sel(8.)],
            json!({"pp_mode":"free_place","pp_position":0.,"pp_offset_z":z}),
            vec![Input::Enter],
        );
        nurbs::samples(&r.create[0], 24)
    };
    for (a, b) in place(0.).iter().zip(place(1.25)) {
        assert!((dist(*a, b) - 1.25).abs() < 1e-7);
    }
}

#[test]
fn custom_rail_halves_share_endpoints_and_never_delete_unrelated_sources() {
    let top = curve("top", vec![[-12., 1., 0.], [12., 1., 0.]], false);
    let spare = curve("spare", vec![[0., 0., 0.], [0., 0., 5.]], false);
    let r = run(
        CUSTOM_RAIL,
        vec![rail_sel(8.), top, spare],
        json!({"cr_delete_curves":true}),
        vec![Input::Enter],
    );
    assert_eq!(r.create.len(), 2);
    assert_eq!(r.delete, vec!["rail", "top"]);
    let a = nurbs::samples(&r.create[0], 64);
    let b = nurbs::samples(&r.create[1], 64);
    assert!(dist(a[0], *b.last().unwrap()) < 1e-6 && dist(*a.last().unwrap(), b[0]) < 1e-6);
}

#[test]
fn manual_resize_and_projection_must_be_explicit() {
    let mut object = solid("source", cuboid([0.; 3], [2.; 3]));
    let r = Tools::step(&event(
        RESIZE,
        Input::Enter,
        vec![object.clone()],
        json!({"rs_keep_original":false}),
    ))
    .unwrap();
    assert!(r.error.is_some() && r.delete.is_empty());
    object.kind = "brep".into();
    let outline = curve(
        "loop",
        vec![[0., 0., 2.], [1., 0., 2.], [1., 1., 2.], [0., 1., 2.]],
        true,
    );
    let r = Tools::step(&event(
        SURFACE_PULLBACK,
        Input::Enter,
        vec![object, outline],
        json!({}),
    ))
    .unwrap();
    assert!(r.error.is_some() && r.replace.is_empty() && r.delete.is_empty());
}

#[test]
fn object_on_curve_copies_only_objects_in_the_requested_interval() {
    let guide = curve("guide", vec![[0.; 3], [10., 0., 0.]], false);
    let item = solid("bead", cuboid([0.; 3], [1.; 3]));
    let reply = run(
        OBJECT_ON_CURVE,
        vec![guide, item],
        json!({"ooc_count":3,"ooc_start":20.,"ooc_end":80.,"ooc_z":2.}),
        vec![Input::Enter],
    );
    let transform = reply.transform.unwrap();
    assert!(transform.keep_original && transform.matrices.is_empty());
    assert_eq!(transform.per_object.len(), 3);
    for (copy, x) in transform.per_object.iter().zip([2., 5., 8.]) {
        assert_eq!(copy.id, "bead");
        assert!(dist(apply(&copy.matrix, [0.; 3]), [x, 0., 2.]) < 1e-8);
    }
}

#[test]
fn curve_transform_holds_either_end_and_is_continuous_at_bend() {
    let points: Vec<_> = (0..=100).map(|i| [i as f64 / 10., 0., 0.]).collect();
    let p = transform_wire(&points, 0.2, 0.6, PI / 2., [0., 0., 1.], 1.5, 0., 1.);
    assert!(dist(p[0], points[0]) < 1e-10);
    assert!(dist(p[60], [2., 6., 0.]) < 1e-8);
    assert!((dist(p[60], p[61]) - 0.1).abs() < 1e-9);
    let reverse = bent(&points, 0.8, 0.4, PI / 2., [0., 0., 1.]);
    assert!(dist(reverse[100], points[100]) < 1e-8 && dist(reverse[0], points[0]) > 1.);
}

#[test]
fn catalog_default_does_not_insert_procedural_meshes() {
    for command in [SETTINGS_LIBRARY, FINDINGS_LIBRARY] {
        let r = Tools::step(&event(command, pt([0.; 3]), vec![], json!({}))).unwrap();
        assert!(!r.done && r.create.is_empty());
    }
}
