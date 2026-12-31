// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use lamynus_addon_abi::session::{Plane, SelectedMesh};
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
    let mut r = SubD::step(&e).unwrap();
    for i in inputs {
        e.state = r.state.clone();
        e.input = i;
        r = SubD::step(&e).unwrap();
        assert!(r.error.is_none(), "{command}: {:?} ({})", r.error, r.prompt);
    }
    assert!(r.done, "{command}: {}", r.prompt);
    r
}

fn pt(p: Vec3) -> Input {
    Input::Point { point: p }
}
fn num(v: f64) -> Input {
    Input::Text { text: fmt(v) }
}

fn obj(id: &str, p: &Poly) -> Selected {
    let m = p.to_mesh();
    Selected {
        id: id.into(),
        kind: "mesh".into(),
        name: id.into(),
        bbox: m.bbox(),
        mesh: Some(SelectedMesh {
            vertices: m.vertices,
            triangles: m.triangles,
        }),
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

fn cube(id: &str) -> (Selected, Poly) {
    let p = subd::box_cage([-1.0; 3], [1.0; 3], [2, 2, 2]);
    (obj(id, &p), p)
}

#[test]
fn primitives_make_closed_cages_and_smooth_shapes() {
    // Matrix 9 Clayoo primitives: the panel opens at once; Enter makes the cage it shows.
    let r = run(BOX, vec![], json!({"cbx_size_x": 4.0, "cbx_size_y": 4.0, "cbx_size_z": 4.0}), vec![Input::Enter]);
    let c = cage_of(&r.create[0]);
    assert_eq!(c.faces.len(), 24, "2×2×2 segments");
    assert!(c.faces.iter().all(|f| f.len() == 4), "a box cage has quads only");
    let m = c.to_mesh();
    assert!(m.is_closed() && (m.volume() - 64.0).abs() < 1e-9, "{}", m.volume());
    let r = run(BOX, vec![], json!({"cbx_seg_x": 4, "cbx_seg_y": 3, "cbx_seg_z": 1}), vec![Input::Enter]);
    assert_eq!(cage_of(&r.create[0]).faces.len(), 2 * (4 * 3 + 4 * 1 + 3 * 1));
    // A click moves it (Position).
    let r = run(BOX, vec![], json!({}), vec![pt([20.0, 0.0, 0.0]), Input::Enter]);
    let c = cage_of(&r.create[0]);
    let cx = c.verts.iter().map(|v| v[0]).sum::<f64>() / c.verts.len() as f64;
    assert!((cx - 20.0).abs() < 1e-9, "{cx}");
    let r = run(SPHERE, vec![], json!({"csp_radius": 5.0}), vec![Input::Enter]);
    let c = cage_of(&r.create[0]);
    assert!(c.faces.iter().all(|f| f.len() == 4), "quad sphere");
    assert!(c.to_mesh().is_closed());
    let r = run(SPHERE, vec![], json!({"csp_mode": "polygonal", "csp_sides": 8, "csp_seg_z": 4, lamynus_addon_abi::session::HOST_CAGES: true}), vec![Input::Enter]);
    let c = cage_of(&r.create[0]);
    assert_eq!(c.faces.iter().filter(|f| f.len() == 3).count(), 16, "three-sided faces at the poles");
    assert!(c.to_mesh().is_closed());
    for (cmd, set, closed) in [
        (CYLINDER, json!({}), true),
        (CYLINDER, json!({"ccy_top_cap": "ngon", "ccy_bottom_cap": "ngon"}), true),
        (CYLINDER, json!({"ccy_top_cap": "none"}), false),
        (CONE, json!({}), true),
        (CONE, json!({"ccn_top_radius": 1.0}), true),
        (TORUS, json!({}), true),
    ] {
        let r = run(cmd, vec![], set.clone(), vec![Input::Enter]);
        let c = cage_of(&r.create[0]);
        let m = c.to_mesh();
        assert_eq!(m.is_closed(), closed, "{cmd} {set}");
        if closed {
            assert!(m.volume() > 0.0, "{cmd} {set}: outward");
        }
    }
    // Cylinder with polygonal caps (8 sides): quads only.
    let r = run(CYLINDER, vec![], json!({}), vec![Input::Enter]);
    assert!(cage_of(&r.create[0]).faces.iter().all(|f| f.len() == 4));
    let r = run(PLANE, vec![], json!({"cpl_seg_x": 3, "cpl_seg_y": 2}), vec![Input::Enter]);
    assert_eq!(cage_of(&r.create[0]).faces.len(), 6);
}

#[test]
fn select_loop_then_extrude_the_selection() {
    let (s, p) = cube("cube-a");
    // Select the faces round the cube's middle (a loop across a vertical edge).
    let r = run(
        SELECT_LOOP,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, -1.0, 0.0]), Input::Enter],
    );
    assert!(r.messages[0].contains("faces selected"));
    let sel = selected_faces("cube-a", &p);
    assert!(sel.len() >= 4, "{sel:?}");
    let r = run(EXTRUDE, vec![s.clone()], json!({}), vec![num(0.5)]);
    let q = cage_of(&r.replace[0].geo);
    assert_eq!(
        q.faces.len(),
        p.faces.len() + 4 * sel.len() - 2 * (sel.len()),
        "side walls of a band"
    );
    assert!(q.to_mesh().is_closed());
}

#[test]
fn pick_a_face_to_inset_and_collapse() {
    let (s, p) = cube("cube-b");
    let r = run(
        INSET,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, 0.5, 0.0]), num(0.3)],
    );
    let q = cage_of(&r.replace[0].geo);
    assert_eq!(q.faces.len(), p.faces.len() + 4);
    assert!(q.to_mesh().is_closed());
    let r = run(
        EXTRACT,
        vec![obj("cube-c", &p)],
        json!({}),
        vec![pt([0.5, 0.5, 0.0])],
    );
    assert_eq!(r.create.len(), 1);
    assert_eq!(cage_of(&r.replace[0].geo).faces.len(), p.faces.len() - 1);
}

#[test]
fn quick_selections() {
    let (s, p) = cube("cube-d");
    run(SELECT_ALL, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert_eq!(selected_faces("cube-d", &p).len(), p.faces.len());
    run(INVERT, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert!(selected_faces("cube-d", &p).is_empty());
    run(
        PAINT,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, 0.5, 0.0]), Input::Enter],
    );
    assert_eq!(selected_faces("cube-d", &p).len(), 1);
    run(GROW, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert_eq!(
        selected_faces("cube-d", &p).len(),
        5,
        "a face and its four neighbours"
    );
    run(SHRINK, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert_eq!(selected_faces("cube-d", &p).len(), 1);
    run(SELECT_NONE, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert!(selected_faces("cube-d", &p).is_empty());
    run(
        SELECT_COPLANAR,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, 0.5, 0.0]), Input::Enter],
    );
    assert_eq!(
        selected_faces("cube-d", &p).len(),
        4,
        "the top's four faces"
    );
    run(
        SELECTION_SETS,
        vec![s.clone()],
        json!({"sd_set_name": "top"}),
        vec![Input::Enter],
    );
    run(SELECT_NONE, vec![s.clone()], json!({}), vec![Input::Enter]);
    run(
        SELECTION_SETS,
        vec![s.clone()],
        json!({"sd_set_name": "top"}),
        vec![
            Input::Option {
                name: "Action".into(),
                value: Some("Load".into()),
            },
            Input::Enter,
        ],
    );
    assert_eq!(selected_faces("cube-d", &p).len(), 4);
}

#[test]
fn level_honours_creases_and_divide_splits() {
    let (s, p) = cube("cube-e");
    // Crease the top border loop and smooth: the top edge stays sharper than the bottom.
    run(
        CREASE,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, -1.0, 1.0])],
    );
    assert!(!creases("cube-e", &p).is_empty());
    let r = run(LEVEL, vec![s.clone()], json!({}), vec![num(3.0)]);
    let m = mesh_of(&r.replace[0].geo);
    assert!(m.is_closed());
    // Along the creased top border the cage edge stays; the smooth bottom edge rounds in.
    let reach = |up: bool| {
        m.vertices
            .iter()
            .filter(|v| if up { v[2] > 0.999 } else { v[2] < -0.999 })
            .map(|v| v[1].abs())
            .fold(0.0, f64::max)
    };
    assert!((reach(true) - 1.0).abs() < 1e-9, "creased: {}", reach(true));
    assert!(reach(false) < 0.9, "smooth: {}", reach(false));
    let r = run(
        DIVIDE,
        vec![obj("cube-f", &p)],
        json!({}),
        vec![Input::Enter],
    );
    assert_eq!(cage_of(&r.replace[0].geo).faces.len(), 4 * p.faces.len());
}

#[test]
fn knife_split_sides_shell_fill_symmetry() {
    let (_, p) = cube("cube-g");
    let r = run(
        KNIFE,
        vec![obj("cube-g", &p)],
        json!({}),
        vec![pt([-5.0, 0.25, 0.0]), pt([5.0, 0.25, 0.0])],
    );
    let q = cage_of(&r.replace[0].geo);
    assert!(q.faces.len() > p.faces.len());
    assert!(q.to_mesh().is_closed());
    let r = run(
        SPLIT_SIDES,
        vec![obj("cube-h", &p)],
        json!({}),
        vec![num(0.5), pt([0.5, -1.0, 1.0])],
    );
    assert!(cage_of(&r.replace[0].geo).faces.len() > p.faces.len());
    // Open a hole, fill it, shell it.
    let top: BTreeSet<usize> = (0..p.faces.len())
        .filter(|&f| (p.face_center(f)[2] - 1.0).abs() < 1e-9)
        .collect();
    let open = p.without_faces(&top);
    let r = run(FILL, vec![obj("o1", &open)], json!({}), vec![Input::Enter]);
    assert!(cage_of(&r.replace[0].geo).naked_edges().is_empty());
    let r = run(SHELL, vec![obj("o2", &open)], json!({}), vec![num(0.2)]);
    assert!(mesh_of(&r.replace[0].geo).is_closed());
    let r = run(SYMMETRY, vec![obj("o3", &p)], json!({}), vec![Input::Enter]);
    let q = cage_of(&r.replace[0].geo);
    assert!(
        q.to_mesh().is_closed(),
        "the mirrored halves weld at the seam"
    );
    assert_eq!(q.verts.len(), p.verts.len());
}

#[test]
fn bridge_two_openings_and_weld() {
    // A tube with both ends open.
    let rows: Vec<Vec<Vec3>> = (0..3)
        .map(|i| {
            (0..8)
                .map(|j| {
                    let a = TAU * j as f64 / 8.0;
                    [2.0 * a.cos(), 2.0 * a.sin(), i as f64]
                })
                .collect()
        })
        .collect();
    let tube = subd::grid(&rows, false, true);
    // Two tubes far apart in one object: bridge their facing openings.
    let mut two = tube.clone();
    let base = two.verts.len() as u32;
    two.verts
        .extend(tube.verts.iter().map(|v| [v[0], v[1], v[2] + 5.0]));
    two.faces.extend(
        tube.faces
            .iter()
            .map(|f| f.iter().map(|i| i + base).collect()),
    );
    let r = run(BRIDGE, vec![obj("t", &two)], json!({}), vec![num(2.0)]);
    let q = cage_of(&r.replace[0].geo);
    assert_eq!(q.faces.len(), two.faces.len() + 8 * 2);
    let r = run(
        WELD,
        vec![obj("w", &two.welded(1e-9))],
        json!({}),
        vec![Input::Enter],
    );
    assert!(r.done);
}

#[test]
fn curves_and_surfaces_become_cages() {
    let line = Selected {
        id: "c".into(),
        kind: "curve".into(),
        points: (0..=10).map(|k| [k as f64, 0.0, 0.0]).collect(),
        ..Default::default()
    };
    let r = run(
        PIPE,
        vec![line.clone()],
        json!({"sd_levels": 1}),
        vec![num(1.0)],
    );
    assert!(mesh_of(&r.create[0]).is_closed());
    let circle = Selected {
        id: "k".into(),
        kind: "curve".into(),
        closed: true,
        points: (0..32)
            .map(|k| {
                let a = TAU * k as f64 / 32.0;
                [3.0 * a.cos(), 3.0 * a.sin(), 0.0]
            })
            .collect(),
        ..Default::default()
    };
    let r = run(
        FROM_CURVE,
        vec![circle.clone()],
        json!({"sd_levels": 2}),
        vec![Input::Enter],
    );
    assert!(mesh_of(&r.create[0]).is_closed());
    let prof = Selected {
        id: "p".into(),
        kind: "curve".into(),
        points: vec![[2.0, 0.0, 0.0], [3.0, 0.0, 1.0], [2.0, 0.0, 2.0]],
        ..Default::default()
    };
    let r = run(
        REVOLVE,
        vec![prof],
        json!({}),
        vec![pt([0.0; 3]), pt([0.0, 0.0, 1.0])],
    );
    assert!(!mesh_of(&r.create[0]).triangles.is_empty());
    let upper = Selected {
        id: "u".into(),
        kind: "curve".into(),
        closed: true,
        points: circle.points.iter().map(|p| [p[0], p[1], 4.0]).collect(),
        ..Default::default()
    };
    let r = run(
        LOFT,
        vec![circle.clone(), upper.clone()],
        json!({}),
        vec![Input::Enter],
    );
    assert!(!mesh_of(&r.create[0]).triangles.is_empty());
    let r = run(
        FROM_2_CURVES,
        vec![circle, upper],
        json!({}),
        vec![Input::Enter],
    );
    assert!(!mesh_of(&r.create[0]).triangles.is_empty());
    // A grid cage converts to one NURBS surface.
    let rows: Vec<Vec<Vec3>> = (0..4)
        .map(|i| {
            (0..5)
                .map(|j| [i as f64, j as f64, ((i + j) % 2) as f64 * 0.3])
                .collect()
        })
        .collect();
    let g = subd::grid(&rows, false, false);
    assert!(grid_rows(&g).is_some());
    let r = run(TO_NURBS, vec![obj("g", &g)], json!({}), vec![Input::Enter]);
    assert!(matches!(r.create[0], Geo::Surface { size: [4, 5], .. }));
    // Rebuild turns the 4 × 5 grid into 6 × 3 points.
    let r = run(REBUILD, vec![obj("g", &g)], json!({}), vec![opt("U", "6"), opt("V", "3"), Input::Enter]);
    let q = cage_of(r.replace.first().map(|x| &x.geo).or(r.create.first()).expect("rebuilt"));
    let rows = grid_rows(&q).expect("grid");
    assert_eq!((rows.len().min(rows[0].len()), rows.len().max(rows[0].len())), (3, 6));
}

#[test]
fn plane_surface_converts_to_its_four_points() {
    let g = Geo::Surface {
        degree: [1, 1],
        size: [2, 2],
        points: vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]],
        weights: vec![],
        knots: [vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]],
    };
    let p = control_net_cage(&g).expect("cage");
    assert_eq!((p.verts.len(), p.faces.len()), (4, 1));
    // Rebuilt to 5 × 5 it stays flat.
    let rows = rebuild_rows(&grid_rows(&p).unwrap(), 5, 5);
    assert!(rows.iter().flatten().all(|v| v[2].abs() < 1e-12));
    assert!((rows[2][2][0] - 5.0).abs() < 1e-9 && (rows[2][2][1] - 5.0).abs() < 1e-9);
}

#[test]
fn append_quad_welds_to_cage_points() {
    let rows: Vec<Vec<Vec3>> = (0..2).map(|i| (0..2).map(|j| [i as f64, j as f64, 0.0]).collect()).collect();
    let p = subd::grid(&rows, false, false);
    // Two corners on the cage's edge x = 1 (picked a little off), two new ones beyond it.
    let (q, f) = append_quad(&p, &[[1.02, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0], [1.0, 0.99, 0.0]], [0.0, 0.0, 1.0]);
    assert_eq!(q.verts.len(), 6, "two points reused, two added");
    assert_eq!(q.faces[f].len(), 4);
    // Welded: the shared edge has two faces and runs opposite ways in them.
    let ef = q.edge_faces();
    assert_eq!(ef.values().filter(|fs| fs.len() == 2).count(), 1);
    assert_eq!(q.naked_edges().len(), 6);
}

#[test]
fn item_moves_only_the_selection() {
    let (s, p) = cube("cube-i");
    run(
        PAINT,
        vec![s.clone()],
        json!({}),
        vec![pt([0.5, 0.5, 0.0]), Input::Enter],
    );
    let r = run(
        ITEM,
        vec![s.clone()],
        json!({}),
        vec![pt([0.0; 3]), pt([0.0, 0.0, 1.0])],
    );
    let q = cage_of(&r.replace[0].geo);
    let top = q.verts.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
    assert!((top - 2.0).abs() < 1e-9);
    assert_eq!(
        q.verts.iter().filter(|v| v[2] > 1.5).count(),
        4,
        "only that face's corners moved"
    );
    let _ = p;
}

#[test]
fn every_command_starts() {
    for c in SubD::SESSION_COMMANDS {
        let r = SubD::step(&event(c, Input::Start, vec![], json!({}))).unwrap();
        assert!(!r.done && !r.prompt.is_empty(), "{c}");
    }
}

// ---- TSClay: T-Splines-style commands ------------------------------------------------------

/// A 4 × 4 mm plate of 4 × 4 faces in the XY plane, normals up.
fn plate(id: &str) -> (Selected, Poly) {
    let rows: Vec<Vec<Vec3>> = (0..5)
        .map(|i| (0..5).map(|j| [i as f64, j as f64, 0.0]).collect())
        .collect();
    let p = subd::grid(&rows, false, false).oriented();
    let p = if p.face_normal(0)[2] < 0.0 { p.flipped() } else { p };
    (obj(id, &p), p)
}

fn opt(name: &str, value: &str) -> Input {
    Input::Option {
        name: name.into(),
        value: Some(value.into()),
    }
}

/// The object as Lamynus hands it back after a replacement.
fn back(id: &str, r: &Reply) -> (Selected, Poly) {
    let g = &r.replace.iter().find(|x| x.id == id).expect("replaced").geo;
    let p = cage_of(g);
    (obj(id, &p), p)
}

/// Thicken a plate 1 mm and smooth it 3 levels; how far the flat top and the side reach in x.
fn thick_plate(id: &str, crease_edges: bool) -> (f64, f64, Poly) {
    let (s, _) = plate(id);
    let r = run(
        THICKEN,
        vec![s],
        json!({}),
        vec![opt("CreaseEdges", if crease_edges { "Yes" } else { "No" }), num(1.0)],
    );
    assert!(r.messages.join(" ").contains("1 mm"), "{:?}", r.messages);
    let (s, cage) = back(id, &r);
    assert_eq!(cage.verts.len(), 50, "two layers of 25 points");
    assert!(cage.to_mesh().is_closed(), "the thickened plate is closed");
    let r = run(LEVEL, vec![s], json!({}), vec![num(3.0)]);
    let m = mesh_of(&r.replace[0].geo);
    assert!(m.is_closed());
    let band = |v: &&Vec3| (v[1] - 2.0).abs() < 0.3;
    let top = m.vertices.iter().filter(band).filter(|v| (v[2] - 1.0).abs() < 1e-6).map(|v| v[0]).fold(f64::MIN, f64::max);
    let side = m.vertices.iter().filter(band).map(|v| v[0]).fold(f64::MIN, f64::max);
    (top, side, cage)
}

#[test]
fn thicken_rim_round_without_crease_edges_and_square_with_them() {
    // The user's T-Splines habit: Thicken without CreaseEdges gives soft rounded rims, with
    // CreaseEdges the rims stay square. The creases have to survive Lamynus storing the cage and
    // giving it back to Subdivision Level.
    let (top, side, _) = thick_plate("thick-round", false);
    assert!(top < 3.6, "round: the flat top stops inside the border ({top})");
    assert!(side > 3.4 && side < 3.99, "round: the side bulges between the layers ({side})");
    let (top, side, _) = thick_plate("thick-square", true);
    assert!((top - 4.0).abs() < 1e-6, "square: the top runs to the border ({top})");
    assert!((side - 4.0).abs() < 1e-6, "square: the side wall is flat ({side})");
}

#[test]
fn thicken_direction_and_refusals() {
    let (s, _) = plate("thick-dir");
    for (dir, lo, hi) in [("Normal", 0.0, 1.0), ("Reverse", -1.0, 0.0), ("Both", -0.5, 0.5)] {
        let r = run(THICKEN, vec![s.clone()], json!({}), vec![opt("Direction", dir), num(1.0)]);
        let m = mesh_of(&r.replace[0].geo);
        let zmin = m.vertices.iter().map(|v| v[2]).fold(f64::MAX, f64::min);
        let zmax = m.vertices.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
        assert!((zmin - lo).abs() < 1e-9 && (zmax - hi).abs() < 1e-9, "{dir}: {zmin}..{zmax}");
        assert!(m.volume() > 0.0, "{dir}: outward ({})", m.volume());
    }
    // Never silent: no object, or a zero thickness, says why.
    let r = SubD::step(&event(THICKEN, Input::Enter, vec![], json!({}))).unwrap();
    assert!(r.error.is_some() && !r.done);
    let mut e = event(THICKEN, Input::Start, vec![s.clone()], json!({}));
    let r0 = SubD::step(&e).unwrap();
    e.state = r0.state;
    e.input = num(0.0);
    let r = SubD::step(&e).unwrap();
    assert!(!r.done && r.error.as_deref().unwrap_or("").contains("thickness"), "{:?}", r.error);
}

#[test]
fn creases_follow_edits_and_crease_vertices_and_remove() {
    let (s, p) = cube("cr-follow");
    // Crease the top border loop.
    run(CREASE, vec![s.clone()], json!({}), vec![pt([0.5, -1.0, 1.0])]);
    let n0 = creases("cr-follow", &p).len();
    assert!(n0 >= 2, "{n0}");
    // Edit Item moves the whole cage: the creases move with it (they were lost before).
    let r = run(ITEM, vec![s.clone()], json!({}), vec![pt([0.0; 3]), pt([5.0, 0.0, 0.0])]);
    let (s, q) = back("cr-follow", &r);
    assert_eq!(creases("cr-follow", &q).len(), n0, "creases moved with the cage");
    // Divide splits each creased edge in two: both halves stay creased.
    let r = run(DIVIDE, vec![s.clone()], json!({}), vec![Input::Enter]);
    let (s, q) = back("cr-follow", &r);
    assert_eq!(creases("cr-follow", &q).len(), 2 * n0);
    // A creased point (Pick=Vertex) is a corner.
    let (sv, pv) = cube("cr-vertex");
    run(CREASE, vec![sv.clone()], json!({}), vec![opt("Pick", "Vertex"), pt([1.0, 1.0, 1.0])]);
    assert_eq!(sharpness("cr-vertex", &pv).verts.len(), 1);
    let r = run(LEVEL, vec![sv.clone()], json!({}), vec![num(3.0)]);
    let m = mesh_of(&r.replace[0].geo);
    assert!(m.vertices.iter().any(|v| (v[0] - 1.0).abs() < 1e-9 && (v[1] - 1.0).abs() < 1e-9 && (v[2] - 1.0).abs() < 1e-9), "the corner stays at its point");
    // Remove Creases, Enter: all of them go.
    let r = run(REMOVE_CREASES, vec![s.clone()], json!({}), vec![Input::Enter]);
    assert!(r.messages.join(" ").contains("removed"), "{:?}", r.messages);
    assert!(creases("cr-follow", &q).is_empty());
    let r = SubD::step(&event(REMOVE_CREASES, Input::Enter, vec![s], json!({}))).unwrap();
    assert!(r.error.as_deref().unwrap_or("").contains("no creases"), "{:?}", r.error);
}

#[test]
fn extrude_keeps_creases_on_the_moved_faces() {
    let (s, p) = plate("ex-cr");
    // Crease an inner edge of face 5 area, then extrude that face: the crease moves up.
    let f = 5usize;
    let face = p.faces[f].clone();
    let mid = scale(add(p.verts[face[0] as usize], p.verts[face[1] as usize]), 0.5);
    run(CREASE, vec![s.clone()], json!({}), vec![opt("Pick", "Edge"), pt(mid)]);
    assert_eq!(creases("ex-cr", &p).len(), 1);
    let r = run(EXTRUDE, vec![s], json!({}), vec![pt(p.face_center(f)), num(2.0)]);
    let (_, q) = back("ex-cr", &r);
    let cr = creases("ex-cr", &q);
    assert!(!cr.is_empty(), "the crease is kept");
    assert!(cr.iter().any(|e| q.verts[e.0 as usize][2] > 1.9 && q.verts[e.1 as usize][2] > 1.9), "a creased edge on the moved face");
}

#[test]
fn unweld_insert_point_slide() {
    let (s, p) = plate("uw");
    let before = p.naked_edges().len();
    // A cut across the plate along x = 2.
    let r = run(UNWELD, vec![s], json!({}), vec![pt([2.0, 2.5, 0.0])]);
    let (_, q) = back("uw", &r);
    assert_eq!(q.naked_edges().len(), before + 8, "the plate is open along the loop");
    assert_eq!(q.verts.len(), 30);

    let (s, p) = plate("ip");
    let r = run(INSERT_POINT, vec![s], json!({}), vec![num(0.25), pt([4.0, 2.5, 0.0])]);
    let (_, q) = back("ip", &r);
    assert_eq!(q.verts.len(), p.verts.len() + 1);
    assert!(q.verts.iter().any(|v| (v[0] - 4.0).abs() < 1e-9 && ((v[1] - 2.25).abs() < 1e-9 || (v[1] - 2.75).abs() < 1e-9)));

    let (s, _) = plate("sl");
    let r = run(SLIDE, vec![s], json!({}), vec![num(0.25), pt([2.0, 2.5, 0.0])]);
    let (_, q) = back("sl", &r);
    let xs: BTreeSet<i64> = q.verts.iter().filter(|v| (v[0] - 2.0).abs() < 0.3).map(|v| (v[0] * 100.0).round() as i64).collect();
    assert_eq!(xs.len(), 1, "the loop moved as one: {xs:?}");
    assert!(xs.iter().all(|x| (x - 200).abs() == 25));
}

#[test]
fn merge_flatten_uniform_extrude_along_weight_smooth_toggle() {
    // Merge two plates whose borders face each other.
    let (a, pa) = plate("mg-a");
    let mut pb = pa.clone();
    for v in &mut pb.verts {
        v[0] += 4.2;
    }
    let b = obj("mg-b", &pb);
    let r = run(MERGE, vec![a, b], json!({}), vec![pt([4.0, 2.5, 0.0]), pt([4.2, 2.5, 0.0])]);
    assert_eq!(r.delete, vec!["mg-b".to_string()]);
    let (_, q) = back("mg-a", &r);
    assert_eq!(q.verts.len(), 45);
    assert_eq!(q.faces.len(), 32);

    // Flatten a bumpy plate.
    let (_, mut bumpy) = plate("fl");
    bumpy.verts[12][2] = 0.6;
    let r = run(FLATTEN, vec![obj("fl", &bumpy)], json!({}), vec![Input::Enter]);
    let (_, q) = back("fl", &r);
    let zs: Vec<f64> = q.verts.iter().map(|v| v[2]).collect();
    let spread = zs.iter().cloned().fold(f64::MIN, f64::max) - zs.iter().cloned().fold(f64::MAX, f64::min);
    assert!(spread < 0.2, "flattened ({spread})");
    let (c, n) = lamynus_addon_geom::subd::ts::best_plane(&q.verts).unwrap();
    assert!(q.verts.iter().all(|v| dot(sub(*v, c), n).abs() < 1e-9));

    // Smooth (Blender) pulls a bump back toward its neighbours, also along the normal.
    let (_, mut bump) = plate("sm");
    bump.verts[12][2] = 1.0;
    let r = run(SMOOTH, vec![obj("sm", &bump)], json!({}), vec![num(3.0)]);
    let (_, q) = back("sm", &r);
    assert!(q.verts[12][2] < 0.5, "smoothed bump {:?}", q.verts[12]);
    assert_eq!(q.verts[0], bump.verts[0], "open border stays");
    // The Hub's slider: a small strength barely moves the bump, a big one flattens it, and the
    // result grows steadily with the strength (no jumps between whole passes).
    let height = |k: &str| {
        let r = run(SMOOTH, vec![obj("sm", &bump)], json!({}), vec![opt("Strength", k), Input::Enter]);
        back("sm", &r).1.verts[12][2]
    };
    let (soft, half, one, strong) = (height("0.1"), height("0.5"), height("1"), height("6"));
    assert!(soft > 0.9 && soft < 1.0, "a touch {soft}");
    assert!(soft > half && half > one && one > strong, "{soft} {half} {one} {strong}");
    assert!((one - 0.5).abs() < 1e-9, "one pass halves the bump ({one})");
    assert!(strong < 0.2, "strong {strong}");

    // Make Uniform pulls a displaced inner point back between its neighbours.
    let (_, mut uneven) = plate("mu");
    uneven.verts[12] = [2.6, 2.6, 0.0];
    let r = run(MAKE_UNIFORM, vec![obj("mu", &uneven)], json!({}), vec![num(30.0)]);
    let (_, q) = back("mu", &r);
    assert!(dist(q.verts[12], [2.0, 2.0, 0.0]) < 0.05, "{:?}", q.verts[12]);

    // Extrude a face along a curve.
    let (s, p) = plate("eac");
    let cv = Selected {
        id: "path".into(),
        kind: "curve".into(),
        name: "path".into(),
        points: vec![[1.5, 1.5, 0.0], [1.5, 1.5, 3.0], [1.5, 4.0, 5.0]],
        ..Default::default()
    };
    let r = run(EXTRUDE_CURVE, vec![s, cv], json!({}), vec![pt([1.5, 1.5, 0.0]), num(4.0)]);
    let (_, q) = back("eac", &r);
    assert_eq!(q.faces.len(), p.faces.len() + 16);
    assert!(q.verts.iter().any(|v| v[2] > 4.0), "it follows the curve up");

    // Weight pulls the smooth surface toward a cage point.
    let (s, p) = cube("wt");
    let reach = |id: &str, s: &Selected| {
        let r = run(LEVEL, vec![s.clone()], json!({}), vec![num(3.0)]);
        let _ = id;
        mesh_of(&r.replace[0].geo).vertices.iter().map(|v| v[0] + v[1] + v[2]).fold(f64::MIN, f64::max)
    };
    let plain = reach("wt", &obj("wt-plain", &p));
    run(WEIGHT, vec![s.clone()], json!({}), vec![num(1.5), pt([1.0, 1.0, 1.0])]);
    let weighted = reach("wt", &s);
    assert!(weighted > plain + 0.05 && weighted < 3.0, "{plain} → {weighted}");
    let mut e = event(WEIGHT, Input::Start, vec![s.clone()], json!({}));
    e.state = SubD::step(&e).unwrap().state;
    e.input = num(9.0);
    e.state = SubD::step(&e).unwrap().state;
    e.input = pt([1.0, 1.0, 1.0]);
    let r = SubD::step(&e).unwrap();
    assert!(r.error.as_deref().unwrap_or("").contains("1 to 5"), "{:?}", r.error);

    // Smooth Toggle: to the smooth mesh and back to the same cage, creases intact.
    let (s, p) = cube("st");
    run(CREASE, vec![s.clone()], json!({}), vec![pt([0.5, -1.0, 1.0])]);
    let n0 = creases("st", &p).len();
    let r = run(SMOOTH_TOGGLE, vec![s], json!({}), vec![]);
    let (s2, smooth) = back("st", &r);
    assert!(smooth.faces.len() > p.faces.len());
    let r = run(SMOOTH_TOGGLE, vec![s2], json!({}), vec![]);
    let (_, cage) = back("st", &r);
    assert_eq!(cage.faces.len(), p.faces.len());
    assert_eq!(creases("st", &cage).len(), n0);
}

#[test]
fn qa_round_one_fixes() {
    // Symmetry repeats a crease of the kept side on the mirror side.
    let (s, p) = cube("qa-sym");
    let e0 = p
        .edge_faces()
        .keys()
        .copied()
        .find(|e| {
            let (a, b) = (p.verts[e.0 as usize], p.verts[e.1 as usize]);
            a[0] > 0.1 && b[0] > 0.1 && (a[2] - 1.0).abs() < 1e-9 && (b[2] - 1.0).abs() < 1e-9 && (a[1] - b[1]).abs() > 0.5
        })
        .unwrap();
    let mid = scale(add(p.verts[e0.0 as usize], p.verts[e0.1 as usize]), 0.5);
    run(CREASE, vec![s.clone()], json!({}), vec![opt("Pick", "Edge"), pt(mid)]);
    let r = run(SYMMETRY, vec![s], json!({}), vec![Input::Enter]);
    let (_, q) = back("qa-sym", &r);
    let cr = creases("qa-sym", &q);
    assert_eq!(cr.len(), 2, "crease and its mirror");
    assert!(cr.iter().any(|e| q.verts[e.0 as usize][0] < -0.1));

    // Lamynus moves the object itself: the creases follow by index.
    let (s, p) = cube("qa-moved");
    run(CREASE, vec![s], json!({}), vec![pt([0.5, -1.0, 1.0])]);
    let n = creases("qa-moved", &p).len();
    let mut moved = p.clone();
    for v in &mut moved.verts {
        v[0] += 7.0;
    }
    assert_eq!(creases("qa-moved", &moved).len(), n);

    // Insert Point refuses positions at or past the ends.
    let (s, _) = plate("qa-ip");
    for t in [0.0, 1.0, 1.5, -0.3] {
        let mut e = event(INSERT_POINT, Input::Start, vec![s.clone()], json!({}));
        e.state = SubD::step(&e).unwrap().state;
        e.input = num(t);
        e.state = SubD::step(&e).unwrap().state;
        e.input = pt([4.0, 2.5, 0.0]);
        let r = SubD::step(&e).unwrap();
        assert!(!r.done && r.error.as_deref().unwrap_or("").contains("between 0 and 1"), "{t}: {:?}", r.error);
    }

    // Merge: two plates side by side are not openings to join with Enter.
    let (a, pa) = plate("qa-mg-a");
    let mut pb = pa.clone();
    for v in &mut pb.verts {
        v[0] += 4.2;
    }
    let r = SubD::step(&event(MERGE, Input::Enter, vec![a, obj("qa-mg-b", &pb)], json!({}))).unwrap();
    assert!(!r.done && r.error.as_deref().unwrap_or("").contains("not facing"), "{:?}", r.error);

    // Remove Creases leaves a weighted point alone; Weight leaves a creased point a corner.
    let (s, p) = cube("qa-wt");
    run(WEIGHT, vec![s.clone()], json!({}), vec![num(3.0), pt([1.0, 1.0, 1.0])]);
    let r = SubD::step(&event(REMOVE_CREASES, Input::Enter, vec![s.clone()], json!({}))).unwrap();
    assert!(r.error.as_deref().unwrap_or("").contains("no creases"), "{:?}", r.error);
    assert_eq!(sharpness("qa-wt", &p).verts.len(), 1);
    run(CREASE, vec![s.clone()], json!({}), vec![opt("Pick", "Vertex"), pt([1.0, 1.0, 1.0])]);
    let mut e = event(WEIGHT, Input::Start, vec![s.clone()], json!({}));
    e.state = SubD::step(&e).unwrap().state;
    e.input = num(1.0);
    e.state = SubD::step(&e).unwrap().state;
    e.input = pt([1.0, 1.0, 1.0]);
    let r = SubD::step(&e).unwrap();
    assert!(r.error.as_deref().unwrap_or("").contains("creased"), "{:?}", r.error);
    assert!(sharpness("qa-wt", &p).verts.values().all(|k| k.is_infinite()));

    // Unweld of one inner edge cannot open anything: it says so.
    let (s, _) = plate("qa-uw");
    let mut e = event(UNWELD, Input::Start, vec![s], json!({}));
    for i in [opt("Pick", "Edge"), pt([2.0, 2.5, 0.0])] {
        e.state = SubD::step(&e).unwrap().state;
        e.input = i;
    }
    let r = SubD::step(&e).unwrap();
    assert!(!r.done && r.error.as_deref().unwrap_or("").contains("nothing opens"), "{:?}", r.error);

    // Smooth Toggle after Lamynus moved the smooth object: the cage comes back where it is now.
    let (s, p) = cube("qa-st");
    let r = run(SMOOTH_TOGGLE, vec![s], json!({}), vec![]);
    let (_, mut smooth) = back("qa-st", &r);
    for v in &mut smooth.verts {
        v[0] += 10.0;
    }
    let r = run(SMOOTH_TOGGLE, vec![obj("qa-st", &smooth)], json!({}), vec![]);
    let (_, cage) = back("qa-st", &r);
    assert_eq!(cage.faces.len(), p.faces.len());
    let cx = cage.verts.iter().map(|v| v[0]).sum::<f64>() / cage.verts.len() as f64;
    assert!((cx - 10.0).abs() < 1e-6, "{cx}");

    // Thicken too thick for the curvature refuses.
    let rows: Vec<Vec<Vec3>> = (0..12)
        .map(|i| {
            let a = TAU * i as f64 / 12.0;
            (0..4).map(|j| [8.5 * a.cos(), 8.5 * a.sin(), -3.0 + 2.0 * j as f64]).collect()
        })
        .collect();
    let band = finalize(&subd::grid(&rows, true, false));
    let mut e = event(THICKEN, Input::Start, vec![obj("qa-band", &band)], json!({}));
    for i in [opt("Direction", "Reverse"), num(20.0)] {
        e.state = SubD::step(&e).unwrap().state;
        e.input = i;
    }
    let r = SubD::step(&e).unwrap();
    assert!(!r.done && r.error.as_deref().unwrap_or("").contains("too thick"), "{:?}", r.error);
}

#[test]
fn edit_points_moves_one_cage_point_and_keeps_the_smooth_view() {
    let (s, p) = plate("ep");
    // The plate's middle point (2, 2, 0) is pulled 1.5 up (the click is on the plane, the
    // target is above it: the point moves by the same step).
    let r = run(EDIT_POINTS, vec![s.clone()], json!({}), vec![pt([2.05, 1.95, 0.0]), pt([2.05, 1.95, 1.5])]);
    assert!(r.messages.join(" ").contains("1 point moved"), "{:?}", r.messages);
    let (s2, q) = back("ep", &r);
    assert_eq!(q.verts.len(), p.verts.len());
    let lifted: Vec<_> = q.verts.iter().filter(|v| v[2].abs() > 1e-9).collect();
    assert_eq!(lifted.len(), 1, "{lifted:?}");
    assert!(dist(*lifted[0], [2.0, 2.0, 1.5]) < 1e-9, "{lifted:?}");
    // Nothing picked yet: Enter refuses with a message, never a silent end.
    let mut e = event(EDIT_POINTS, Input::Start, vec![s2.clone()], json!({}));
    let r0 = SubD::step(&e).unwrap();
    e.state = r0.state.clone();
    e.input = Input::Enter;
    let r1 = SubD::step(&e).unwrap();
    assert!(!r1.done || r1.error.is_some() || !r1.replace.is_empty(), "silent end: {:?}", r1.messages);
    // Smooth view: the cage behind it is edited and the object stays smooth.
    let r = run(SMOOTH_TOGGLE, vec![s2], json!({}), vec![]);
    let (sm, smooth) = back("ep", &r);
    assert!(smooth.verts.len() > q.verts.len());
    let r = run(EDIT_POINTS, vec![sm], json!({}), vec![pt([0.0, 0.0, 0.0]), pt([0.0, 0.0, -1.0])]);
    assert!(r.messages.join(" ").contains("smooth view"), "{:?}", r.messages);
    let (sm2, smooth2) = back("ep", &r);
    assert_eq!(smooth2.verts.len(), smooth.verts.len(), "still smooth");
    let r = run(SMOOTH_TOGGLE, vec![sm2], json!({}), vec![]);
    let (_, cage) = back("ep", &r);
    assert_eq!(cage.verts.len(), p.verts.len(), "back to the 25-point cage");
    assert!(cage.verts.iter().any(|v| dist(*v, [0.0, 0.0, -1.0]) < 1e-9), "corner moved down");
    assert!(cage.verts.iter().any(|v| dist(*v, [2.0, 2.0, 1.5]) < 1e-9), "first move kept");
}

#[test]
fn hub_runs_the_picked_tool_and_restarts_when_the_tool_changes() {
    // Sphere from the hub: same cage as the Sphere command itself.
    let r = run(HUB, vec![], json!({"hub_tool": "sphere", "csp_radius": 4.0}), vec![Input::Enter]);
    let direct = run(SPHERE, vec![], json!({"csp_radius": 4.0}), vec![Input::Enter]);
    assert_eq!(r.create, direct.create);
    assert!(r.notes.iter().any(|(_, t)| t.contains("Sphere")), "{:?}", r.notes);
    // Thicken a plate from the hub.
    let (s, _) = plate("hub-plate");
    let r = run(HUB, vec![s], json!({"hub_tool": "thicken"}), vec![opt("CreaseEdges", "Yes"), num(1.0)]);
    let (_, cage) = back("hub-plate", &r);
    assert_eq!(cage.verts.len(), 50);
    // Changing the tool while a step is pending starts the new tool from its first prompt.
    let mut e = event(HUB, Input::Start, vec![], json!({"hub_tool": "box"}));
    let r = SubD::step(&e).unwrap();
    let _box_prompt = r.prompt.clone();
    e.state = r.state.clone();
    e.input = pt([0.0, 0.0, 0.0]);
    let r = SubD::step(&e).unwrap();
    e.state = r.state.clone();
    e.settings = serde_json::from_value(json!({"hub_tool": "sphere"})).unwrap();
    e.input = pt([1.0, 1.0, 0.0]);
    let r = SubD::step(&e).unwrap();
    let sphere_first = SubD::step(&event(SPHERE, Input::Start, vec![], json!({}))).unwrap().prompt;
    assert_eq!(r.prompt, sphere_first, "switching tools restarts");
    // Every hub tool is a TSClay command the add-on runs.
    for (value, code, _) in crate::tsclay::HUB_TOOLS {
        assert!(<SubD as Interactive>::SESSION_COMMANDS.contains(code), "{value}");
    }
}

/// A SubD object as an Lamynus that keeps cages hands it over: its quads (exact) and its triangles.
fn cage_obj(id: &str, g: &Geo) -> Selected {
    let p = cage_of(g);
    let mut s = obj(id, &p);
    s.exact = Some(g.clone());
    s
}

#[test]
fn on_an_lamynus_that_keeps_cages_the_cage_stays_quads_with_its_creases() {
    let host = json!({ lamynus_addon_abi::session::HOST_CAGES: true });
    // Box: a cage of quads, not triangle pairs.
    let r = run(BOX, vec![], json!({ lamynus_addon_abi::session::HOST_CAGES: true, "cbx_size_z": 4.0 }), vec![Input::Enter]);
    let g = r.create[0].clone();
    let Geo::Cage { faces, smooth, sharpness: sh, .. } = &g else { panic!("{g:?}") };
    assert!(faces.iter().all(|f| f.len() == 4), "{faces:?}");
    assert_eq!(faces.len(), 24, "2 × 2 quads on each of 6 sides");
    assert!(*smooth && sh.is_none(), "Lamynus shows a new cage smooth, the cage stays editable");
    // Levels > 0 at creation: the same cage, shown smooth (still editable).
    let r = run(BOX, vec![], json!({ lamynus_addon_abi::session::HOST_CAGES: true, "sd_levels": 2 }), vec![Input::Enter]);
    assert!(matches!(&r.create[0], Geo::Cage { smooth: true, faces, .. } if faces.len() == 24));
    // A crease is saved with the object, and comes back from Lamynus's copy after a restart.
    let s = cage_obj("kc", &g);
    let r = run(CREASE, vec![s], host.clone(), vec![pt([0.0, 2.0, 4.0])]);
    let creased = r.replace[0].geo.clone();
    let Geo::Cage { sharpness: Some(sv), faces, .. } = &creased else { panic!("{creased:?}") };
    assert!(faces.iter().all(|f| f.len() == 4));
    let n = sv["edges"].as_array().unwrap().len();
    assert!(n >= 1, "{sv}");
    with_state(|st| st.creases.clear()); // Lamynus restarted: the add-on forgot
    let s = cage_obj("kc", &creased);
    let p = poly_of(&s).unwrap();
    assert_eq!(sharpness("kc", &p).edges.len(), n, "creases read back from Lamynus's copy");
    // Thicken keeps quads and the creases it makes.
    let (pl, _) = plate("kt");
    let r = run(THICKEN, vec![pl], host.clone(), vec![opt("CreaseEdges", "Yes"), num(1.0)]);
    let Geo::Cage { faces, sharpness: Some(_), .. } = &r.replace[0].geo else { panic!() };
    assert!(faces.iter().all(|f| f.len() == 4));
    // Editing keeps it smooth; Smooth Toggle only flips how Lamynus shows it, and back.
    let sm = creased.clone();
    assert!(matches!(&sm, Geo::Cage { smooth: true, faces, .. } if faces.len() == 24));
    let r = run(EDIT_POINTS, vec![cage_obj("kc", &sm)], host.clone(), vec![pt([0.0, 0.0, 0.0]), pt([-1.0, 0.0, 0.0])]);
    assert!(matches!(&r.replace[0].geo, Geo::Cage { smooth: true, faces, .. } if faces.len() == 24));
    let r = run(SMOOTH_TOGGLE, vec![cage_obj("kc", &sm)], host.clone(), vec![]);
    let boxed = r.replace[0].geo.clone();
    assert!(matches!(&boxed, Geo::Cage { smooth: false, faces, .. } if faces.len() == 24));
    let r = run(SMOOTH_TOGGLE, vec![cage_obj("kc", &boxed)], host.clone(), vec![]);
    assert!(matches!(&r.replace[0].geo, Geo::Cage { smooth: true, .. }));
    // An older Lamynus (no flag) still gets triangles.
    let r = run(BOX, vec![], json!({}), vec![Input::Enter]);
    assert!(matches!(&r.create[0], Geo::Mesh { .. }));
}

/// Clayoo Ring with Clayoo's defaults (size 7, 16 segments, 3/3/2/2, 4 × 1.7 mm): the same
/// 160 cage points as the cage Clayoo saved (read from a user's .3dm, rounded to 0.001 mm).
#[test]
fn clayoo_ring_cage_has_clayoos_points() {
    let clayoo: &[[f64; 3]] = &[[0.000,2.000,8.675],[0.000,2.000,9.525],[3.645,2.000,8.800],[3.320,2.000,8.015],[0.000,2.000,10.375],[3.970,2.000,9.585],[0.000,0.667,10.375],[3.970,0.667,9.585],[0.000,-0.667,10.375],[3.970,-0.667,9.585],[0.000,-2.000,10.375],[3.970,-2.000,9.585],[0.000,-2.000,9.525],[3.645,-2.000,8.800],[0.000,-2.000,8.675],[3.320,-2.000,8.015],[0.000,-0.667,8.675],[3.320,-0.667,8.015],[0.000,0.667,8.675],[3.320,0.667,8.015],[6.735,2.000,6.735],[6.134,2.000,6.134],[7.336,2.000,7.336],[7.336,0.667,7.336],[7.336,-0.667,7.336],[7.336,-2.000,7.336],[6.735,-2.000,6.735],[6.134,-2.000,6.134],[6.134,-0.667,6.134],[6.134,0.667,6.134],[8.800,2.000,3.645],[8.015,2.000,3.320],[9.585,2.000,3.970],[9.585,0.667,3.970],[9.585,-0.667,3.970],[9.585,-2.000,3.970],[8.800,-2.000,3.645],[8.015,-2.000,3.320],[8.015,-0.667,3.320],[8.015,0.667,3.320],[9.525,2.000,0.000],[8.675,2.000,0.000],[10.375,2.000,0.000],[10.375,0.667,0.000],[10.375,-0.667,0.000],[10.375,-2.000,0.000],[9.525,-2.000,0.000],[8.675,-2.000,0.000],[8.675,-0.667,0.000],[8.675,0.667,0.000],[8.800,2.000,-3.645],[8.015,2.000,-3.320],[9.585,2.000,-3.970],[9.585,0.667,-3.970],[9.585,-0.667,-3.970],[9.585,-2.000,-3.970],[8.800,-2.000,-3.645],[8.015,-2.000,-3.320],[8.015,-0.667,-3.320],[8.015,0.667,-3.320],[6.735,2.000,-6.735],[6.134,2.000,-6.134],[7.336,2.000,-7.336],[7.336,0.667,-7.336],[7.336,-0.667,-7.336],[7.336,-2.000,-7.336],[6.735,-2.000,-6.735],[6.134,-2.000,-6.134],[6.134,-0.667,-6.134],[6.134,0.667,-6.134],[3.645,2.000,-8.800],[3.320,2.000,-8.015],[3.970,2.000,-9.585],[3.970,0.667,-9.585],[3.970,-0.667,-9.585],[3.970,-2.000,-9.585],[3.645,-2.000,-8.800],[3.320,-2.000,-8.015],[3.320,-0.667,-8.015],[3.320,0.667,-8.015],[0.000,2.000,-9.525],[0.000,2.000,-8.675],[0.000,2.000,-10.375],[0.000,0.667,-10.375],[0.000,-0.667,-10.375],[0.000,-2.000,-10.375],[0.000,-2.000,-9.525],[0.000,-2.000,-8.675],[0.000,-0.667,-8.675],[0.000,0.667,-8.675],[-3.645,2.000,-8.800],[-3.320,2.000,-8.015],[-3.970,2.000,-9.585],[-3.970,0.667,-9.585],[-3.970,-0.667,-9.585],[-3.970,-2.000,-9.585],[-3.645,-2.000,-8.800],[-3.320,-2.000,-8.015],[-3.320,-0.667,-8.015],[-3.320,0.667,-8.015],[-6.735,2.000,-6.735],[-6.134,2.000,-6.134],[-7.336,2.000,-7.336],[-7.336,0.667,-7.336],[-7.336,-0.667,-7.336],[-7.336,-2.000,-7.336],[-6.735,-2.000,-6.735],[-6.134,-2.000,-6.134],[-6.134,-0.667,-6.134],[-6.134,0.667,-6.134],[-8.800,2.000,-3.645],[-8.015,2.000,-3.320],[-9.585,2.000,-3.970],[-9.585,0.667,-3.970],[-9.585,-0.667,-3.970],[-9.585,-2.000,-3.970],[-8.800,-2.000,-3.645],[-8.015,-2.000,-3.320],[-8.015,-0.667,-3.320],[-8.015,0.667,-3.320],[-9.525,2.000,0.000],[-8.675,2.000,0.000],[-10.375,2.000,0.000],[-10.375,0.667,0.000],[-10.375,-0.667,0.000],[-10.375,-2.000,0.000],[-9.525,-2.000,0.000],[-8.675,-2.000,0.000],[-8.675,-0.667,0.000],[-8.675,0.667,0.000],[-8.800,2.000,3.645],[-8.015,2.000,3.320],[-9.585,2.000,3.970],[-9.585,0.667,3.970],[-9.585,-0.667,3.970],[-9.585,-2.000,3.970],[-8.800,-2.000,3.645],[-8.015,-2.000,3.320],[-8.015,-0.667,3.320],[-8.015,0.667,3.320],[-6.735,2.000,6.735],[-6.134,2.000,6.134],[-7.336,2.000,7.336],[-7.336,0.667,7.336],[-7.336,-0.667,7.336],[-7.336,-2.000,7.336],[-6.735,-2.000,6.735],[-6.134,-2.000,6.134],[-6.134,-0.667,6.134],[-6.134,0.667,6.134],[-3.645,2.000,8.800],[-3.320,2.000,8.015],[-3.970,2.000,9.585],[-3.970,0.667,9.585],[-3.970,-0.667,9.585],[-3.970,-2.000,9.585],[-3.645,-2.000,8.800],[-3.320,-2.000,8.015],[-3.320,-0.667,8.015],[-3.320,0.667,8.015],];
    let host = json!({ lamynus_addon_abi::session::HOST_CAGES: true });
    let r = run(clay_rings::CLAY_RING, vec![], host, vec![Input::Enter]);
    let Geo::Cage { vertices, faces, smooth, .. } = &r.create[0] else { panic!("{:?}", r.create[0]) };
    assert!(*smooth, "shown smooth, the cage stays editable");
    assert_eq!(vertices.len(), 160);
    assert_eq!(faces.len(), 160);
    assert!(faces.iter().all(|f| f.len() == 4));
    for c in clayoo {
        let near = vertices.iter().map(|v| dist(*v, *c)).fold(f64::MAX, f64::min);
        assert!(near < 2e-3, "Clayoo point {c:?} missing ({near})");
    }
    let p = Poly { verts: vertices.clone(), faces: faces.clone() };
    assert!(p.is_closed());
}

#[test]
fn clayoo_signet_ring_is_a_closed_quad_cage_with_a_flat_seal() {
    let host = json!({ lamynus_addon_abi::session::HOST_CAGES: true });
    let r = run(clay_rings::CLAY_SIGNET, vec![], host, vec![Input::Enter]);
    let Geo::Cage { vertices, faces, .. } = &r.create[0] else { panic!() };
    assert_eq!(faces.len(), 16 * 12);
    let p = Poly { verts: vertices.clone(), faces: faces.clone() };
    assert!(p.is_closed());
    // Seal face flat at shoulder thickness above the finger top, 15 × 15 mm.
    let z = vertices.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
    assert!((z - (17.35 / 2.0 + 3.0)).abs() < 1e-9, "{z}");
    let top: Vec<_> = vertices.iter().filter(|v| (v[2] - z).abs() < 1e-9).collect();
    let span = |k: usize| top.iter().map(|v| v[k]).fold(f64::MIN, f64::max) - top.iter().map(|v| v[k]).fold(f64::MAX, f64::min);
    assert!((span(0) - 15.0).abs() < 1e-9 && (span(1) - 15.0).abs() < 1e-9);
    // The smooth surface keeps the finger free: nothing inside the finger circle.
    let m = finalize(&sharpen::subdivide(&p, 3, &Sharpness::default()));
    let inner = m.verts.iter().map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).fold(f64::MAX, f64::min);
    assert!(inner > 17.35 / 2.0 - 0.6, "{inner}");
    // While the panel is open: a preview, nothing created.
    let e = event(clay_rings::CLAY_SIGNET, Input::Start, vec![], json!({}));
    let r = SubD::step(&e).unwrap();
    assert!(!r.done && !r.preview.is_empty());
}

/// `LAMYNUS_CLAY_OBJ=<dir>`: writes the default Clayoo Ring / Signet cages and their smooth
/// surfaces as .obj files (for looking at them).
#[test]
fn clayoo_rings_to_obj() {
    let Some(dir) = std::env::var_os("LAMYNUS_CLAY_OBJ") else { return };
    let dir = std::path::PathBuf::from(dir);
    for (name, cmd, set) in [
        ("ring", clay_rings::CLAY_RING, json!({})),
        ("signet", clay_rings::CLAY_SIGNET, json!({})),
    ] {
        let r = run(cmd, vec![], set, vec![Input::Enter]);
        let p = cage_of(&r.create[0]);
        let p = finalize(&p);
        let m = finalize(&sharpen::subdivide(&p, 3, &Sharpness::default()));
        for (suffix, q) in [("cage", &p), ("smooth", &m)] {
            let mut s = String::new();
            for v in &q.verts {
                s += &format!("v {} {} {}\n", v[0], v[1], v[2]);
            }
            for f in &q.faces {
                s += "f";
                for i in f {
                    s += &format!(" {}", i + 1);
                }
                s += "\n";
            }
            std::fs::write(dir.join(format!("{name}_{suffix}.obj")), s).unwrap();
        }
    }
}

#[test]
fn tsclay_ring_commands_take_the_explicit_rail_in_world_mm() {
    let center = [12.0, -3.0, 4.0];
    let rail = Selected {
        id: "rail".into(), name: "Ring Rail".into(), kind: "curve".into(), closed: true,
        exact: Some(Geo::Circle { center, radius: 10., x: [1.,0.,0.], y: [0.,0.,1.] }),
        ..Default::default()
    };
    for code in [clay_rings::CLAY_RING, clay_rings::CLAY_SIGNET] {
        let settings = json!({ "_lamynus_host_cages": true });
        let result = run(code, vec![rail.clone()], settings.clone(), vec![Input::Enter]);
        let Geo::Cage { vertices, .. } = &result.create[0] else { panic!("expected a cage") };
        let inner = vertices.iter().map(|p| (p[0]-center[0]).hypot(p[2]-center[2])).fold(f64::INFINITY, f64::min);
        assert!((inner-10.).abs() < 1e-6, "{code} inner radius {inner}");
        let mut second = rail.clone();
        second.id = "rail-2".into();
        let bad = event(code, Input::Enter, vec![rail.clone(), second], settings);
        let refused = SubD::step(&bad).unwrap();
        assert!(refused.error.is_some() && refused.create.is_empty());
    }
}
