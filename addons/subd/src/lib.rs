// SPDX-License-Identifier: LGPL-2.1-or-later
//! The **TSClay** menu for Lamynus (Matrix-style SubD, with T-Splines-style edits). A SubD object is a polygon cage (a mesh
//! of quads, written as triangle pairs); `Subdivision Level` smooths it by Catmull–Clark.
//! Creation commands can output the smooth result directly (`Levels` in the builder).
//!
//! Sub-object selection: Lamynus selects whole objects, so the add-on keeps a face selection for
//! each SubD object (Select Loop, Ring, UV, Paint, Grow, Shrink, Invert, All, None, Naked,
//! Creased, Coplanar, Selection Sets). Edit commands work on those faces, or on a face picked
//! on the command line, or on the whole object. The selection is shown while a command runs
//! and stays valid until the object's cage changes outside these commands.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
use lamynus_addon_abi::session::{
    Event, Geo, Input, Interactive, Replacement, Reply, Selected, Vec3, Want, add, cross, dist,
    dot, fmt, norm, rotation, scale, sub, unit,
};
use lamynus_addon_geom::cmd::{Collected, Flow, Show, load, save};
use lamynus_addon_geom::mesh::{Frame, Mesh};
use lamynus_addon_geom::nurbs::Srf;
use lamynus_addon_geom::path::Path;
use lamynus_addon_geom::subd::sharp::{self as sharpen, Sharpness};
use lamynus_addon_geom::subd::ts::{self, Carry};
use lamynus_addon_geom::subd::{self, Edge, Poly, edge};
use lamynus_addon_geom::{fit, interpolate};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::sync::Mutex;

pub const ITEM: &str = "TSClayEditItem";
pub const DIVIDE: &str = "TSClayDivide";
pub const SPLIT_SIDES: &str = "TSClaySplitSides";
pub const INSET: &str = "TSClayInset";
pub const KNIFE: &str = "TSClayKnife";
pub const OFFSET: &str = "TSClayOffset";
pub const EXTRUDE: &str = "TSClayExtrude";
pub const BRIDGE: &str = "TSClayBridge";
pub const APPEND_FACE: &str = "TSClayAppendFace";
pub const PIPE: &str = "TSClayPipe";
pub const CREASE: &str = "TSClayCrease";
pub const FLIP: &str = "TSClayFlipNormals";
pub const PROJECT: &str = "TSClayProjectToPlane";
pub const COLLAPSE: &str = "TSClayCollapse";
pub const MATCH: &str = "TSClayMatch";
pub const WELD: &str = "TSClayWeld";
pub const SYMMETRY: &str = "TSClaySymmetry";
pub const BOX: &str = "TSClayBox";
pub const SPHERE: &str = "TSClaySphere";
pub const CYLINDER: &str = "TSClayCylinder";
pub const CONE: &str = "TSClayCone";
pub const TORUS: &str = "TSClayTorus";
pub const PLANE: &str = "TSClayPlane";
pub const SWEEP1: &str = "TSClaySweep1Rail";
pub const SWEEP2: &str = "TSClaySweep2Rails";
pub const LOFT: &str = "TSClayLoft";
pub const WRAP: &str = "TSClayWrap";
pub const REVOLVE: &str = "TSClayRevolve";
pub const FROM_CURVE: &str = "TSClayFromCurve";
pub const FROM_2_CURVES: &str = "TSClayFrom2Curves";
pub const FILL: &str = "TSClayFill";
pub const SHELL: &str = "TSClayShell";
pub const EXTRACT: &str = "TSClayExtract";
pub const FROM_SURFACE: &str = "TSClayFromSurface";
pub const FROM_TSPLINES: &str = "TSClayFromTSplines";
pub const FROM_MESH: &str = "TSClayFromMesh";
pub const TO_NURBS: &str = "TSClayToNurbs";
pub const SELECTION_SETS: &str = "TSClaySelectionSets";
pub const SELECT_RING: &str = "TSClaySelectRing";
pub const SELECT_LOOP: &str = "TSClaySelectLoop";
pub const SELECT_UV: &str = "TSClaySelectUV";
pub const SELECT_ALL: &str = "TSClaySelectAll";
pub const SELECT_NONE: &str = "TSClaySelectNone";
pub const PAINT: &str = "TSClayPaintSelection";
pub const GROW: &str = "TSClayGrowSelection";
pub const SHRINK: &str = "TSClayShrink";
pub const INVERT: &str = "TSClayInvertSelection";
pub const SELECT_CREASED: &str = "TSClaySelectCreased";
pub const SELECT_NAKED: &str = "TSClaySelectNaked";
pub const SELECT_COPLANAR: &str = "TSClaySelectCoplanar";
pub const LEVEL: &str = "TSClaySubdivisionLevel";
pub const LIBRARY: &str = "TSClayLibrary";
pub const SET_PLANE: &str = "TSClaySetPlane";
pub const RESET_PLANE: &str = "TSClayResetPlane";
pub const ISOCURVES: &str = "TSClayCreateIsocurves";
// T-Splines-style commands added to TSClay (new codes, typeable; T-Splines names as aliases).
pub const THICKEN: &str = "TSClayThicken";
pub const REMOVE_CREASES: &str = "TSClayRemoveCreases";
pub const UNWELD: &str = "TSClayUnweld";
pub const INSERT_POINT: &str = "TSClayInsertPoint";
pub const SLIDE: &str = "TSClaySlide";
pub const MERGE: &str = "TSClayMerge";
pub const FLATTEN: &str = "TSClayFlattenPoints";
pub const MAKE_UNIFORM: &str = "TSClayMakeUniform";
pub const EXTRUDE_CURVE: &str = "TSClayExtrudeAlongCurve";
pub const WEIGHT: &str = "TSClayWeight";
pub const SMOOTH_TOGGLE: &str = "TSClaySmoothToggle";
/// Blender's Smooth Vertices on a cage (Hub button).
pub const SMOOTH: &str = "TSClaySmooth";
pub const EDIT_POINTS: &str = "TSClayEditPoints";
pub const HUB: &str = "TSClayHub";
/// Rebuild the cage's point grid to new counts (replaces the old SubD Library).
pub const REBUILD: &str = "TSClayRebuild";

pub struct SubD;

impl Interactive for SubD {
    const SESSION_COMMANDS: &'static [&'static str] = &[
        ITEM,
        DIVIDE,
        SPLIT_SIDES,
        INSET,
        KNIFE,
        OFFSET,
        EXTRUDE,
        BRIDGE,
        APPEND_FACE,
        PIPE,
        CREASE,
        FLIP,
        PROJECT,
        COLLAPSE,
        MATCH,
        WELD,
        SYMMETRY,
        BOX,
        SPHERE,
        CYLINDER,
        CONE,
        TORUS,
        PLANE,
        SWEEP1,
        SWEEP2,
        LOFT,
        WRAP,
        REVOLVE,
        FROM_CURVE,
        FROM_2_CURVES,
        FILL,
        EXTRACT,
        FROM_SURFACE,
        FROM_TSPLINES,
        FROM_MESH,
        TO_NURBS,
        SELECTION_SETS,
        SELECT_RING,
        SELECT_LOOP,
        SELECT_UV,
        SELECT_ALL,
        SELECT_NONE,
        PAINT,
        GROW,
        SHRINK,
        INVERT,
        SELECT_CREASED,
        SELECT_NAKED,
        SELECT_COPLANAR,
        LEVEL,
        REBUILD,
        SET_PLANE,
        RESET_PLANE,
        ISOCURVES,
        THICKEN,
        REMOVE_CREASES,
        UNWELD,
        INSERT_POINT,
        SLIDE,
        MERGE,
        FLATTEN,
        MAKE_UNIFORM,
        SMOOTH,
        EXTRUDE_CURVE,
        WEIGHT,
        SMOOTH_TOGGLE,
        HUB,
        clay_rings::CLAY_RING,
        clay_rings::CLAY_SIGNET,
    ];
    fn step(e: &Event) -> Result<Reply, String> {
        HOST_CAGES.with(|h| h.set(e.flag(lamynus_addon_abi::session::HOST_CAGES, false)));
        set_host_picks(e);
        OUT_SUB.with(|o| o.borrow_mut().clear());
        let mut r = step_command(e)?;
        if r.done && host_cages() {
            r.sub_select = OUT_SUB.with(|o| std::mem::take(&mut *o.borrow_mut()))
                .into_iter()
                .map(|(id, picks)| lamynus_addon_abi::session::SubSelect { id, picks })
                .collect();
        }
        Ok(r)
    }
}

fn step_command(e: &Event) -> Result<Reply, String> {
    {
        Ok(match e.command.as_str() {
            BOX | SPHERE | CYLINDER | CONE | TORUS | PLANE => clay_primitives::clay_primitive(e),
            PIPE => pipe(e),
            SWEEP1 | SWEEP2 | LOFT => from_surface_command(e),
            REVOLVE => revolve(e),
            FROM_CURVE => from_curve(e),
            FROM_2_CURVES => from_two_curves(e),
            FROM_SURFACE => from_nurbs(e),
            FROM_TSPLINES | FROM_MESH => from_mesh(e),
            TO_NURBS => to_nurbs(e),
            REBUILD => rebuild(e),
            clay_rings::CLAY_RING => clay_rings::clay_ring(e),
            clay_rings::CLAY_SIGNET => clay_rings::clay_signet(e),
            ITEM => item(e),
            DIVIDE => divide(e),
            SPLIT_SIDES => split_sides(e),
            INSET | EXTRUDE | COLLAPSE | EXTRACT => face_edit(e),
            KNIFE => knife(e),
            OFFSET => offset(e),
            BRIDGE => bridge(e),
            APPEND_FACE => append_face(e),
            CREASE => crease(e),
            FLIP => whole(e, "Flip Normals", Carry::Index(vec![]), |p, _| Ok(p.flipped())),
            PROJECT => project(e),
            MATCH => match_curve(e),
            WELD => weld(e),
            SYMMETRY => symmetry(e),
            WRAP => wrap(e),
            FILL => whole(e, "Fill", Carry::Index(vec![]), |p, _| Ok(subd::fill_holes(p))),
            SHELL => shell(e),
            LEVEL => level(e),
            SELECTION_SETS => selection_sets(e),
            SELECT_RING | SELECT_LOOP | SELECT_UV | PAINT | SELECT_COPLANAR => pick_select(e),
            SELECT_ALL | SELECT_NONE | GROW | SHRINK | INVERT | SELECT_CREASED | SELECT_NAKED => {
                quick_select(e)
            }
            SET_PLANE => set_plane(e),
            RESET_PLANE => reset_plane(e),
            ISOCURVES => isocurves(e),
            THICKEN => thicken(e),
            REMOVE_CREASES => remove_creases(e),
            UNWELD => unweld(e),
            INSERT_POINT => insert_point(e),
            SLIDE => slide(e),
            MERGE => merge(e),
            FLATTEN => flatten(e),
            MAKE_UNIFORM => make_uniform(e),
            SMOOTH => tsclay::smooth(e),
            EXTRUDE_CURVE => extrude_curve(e),
            WEIGHT => weight(e),
            SMOOTH_TOGGLE => smooth_toggle(e),
            EDIT_POINTS => edit_points(e),
            HUB => return hub(e),
            other => return Err(format!("unknown command {other}")),
        })
    }
}

// ---- the add-on's sub-object state -----------------------------------------------------------

/// Edge and vertex sharpness of one object, by position.
#[derive(Clone, Default)]
struct StoredSharp {
    edges: BTreeMap<[[i64; 3]; 2], f64>,
    verts: BTreeMap<[i64; 3], f64>,
    /// The same by index, with the cage's signature: used when Lamynus itself moved, turned or
    /// scaled the object (its points are no longer where they were, its topology is the same).
    by_index: Option<((usize, usize), Sharpness)>,
}

/// Face selections, saved sets, creases (by position), the SubD working plane, and the cages
/// behind objects shown smooth by Smooth Toggle.
struct State {
    faces: BTreeMap<String, (usize, usize, BTreeSet<usize>)>,
    sets: BTreeMap<String, Vec<usize>>,
    creases: BTreeMap<String, StoredSharp>,
    plane: Option<(Vec3, Vec3)>,
    /// Object → (signature of the smooth mesh shown, the cage, its sharpness).
    smooth: BTreeMap<String, (Vec<Vec3>, Poly, StoredSharp)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    faces: BTreeMap::new(),
    sets: BTreeMap::new(),
    creases: BTreeMap::new(),
    plane: None,
    smooth: BTreeMap::new(),
});

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    f(&mut g)
}

fn signature(p: &Poly) -> (usize, usize) {
    (p.verts.len(), p.faces.len())
}

/// The faces selected on this object (empty when its cage changed since).
pub fn selected_faces(id: &str, p: &Poly) -> BTreeSet<usize> {
    if host_cages() {
        // Lamynus keeps the selection itself (its T-Spline points / edges / faces).
        return host_picks(id).faces.into_iter().filter(|&i| i < p.faces.len()).collect();
    }
    with_state(|s| match s.faces.get(id) {
        Some((v, f, set)) if (*v, *f) == signature(p) => {
            set.iter().copied().filter(|&i| i < p.faces.len()).collect()
        }
        _ => BTreeSet::new(),
    })
}

pub fn set_selected(id: &str, p: &Poly, faces: BTreeSet<usize>) {
    if host_cages() {
        show_picks(id, &HostPicks { faces: faces.clone(), ..Default::default() });
    }
    let (v, f) = signature(p);
    with_state(|s| {
        s.faces.insert(id.to_owned(), (v, f, faces));
    });
}

fn key(v: Vec3) -> [i64; 3] {
    [
        (v[0] * 1e5).round() as i64,
        (v[1] * 1e5).round() as i64,
        (v[2] * 1e5).round() as i64,
    ]
}

fn edge_key(p: &Poly, e: &Edge) -> [[i64; 3]; 2] {
    let (a, b) = (key(p.verts[e.0 as usize]), key(p.verts[e.1 as usize]));
    [a.min(b), a.max(b)]
}

fn stored_of(p: &Poly, s: &Sharpness) -> StoredSharp {
    // The signature Lamynus will give back (faces of five or more sides come back split).
    let sig = if s.is_empty() {
        (0, 0)
    } else if host_cages() || p.faces.iter().all(|f| f.len() <= 4) {
        signature(p)
    } else {
        signature(&Poly::from_mesh(&finalize(p).to_mesh()))
    };
    StoredSharp {
        by_index: (!s.is_empty()).then(|| (sig, s.clone())),
        edges: s.edges.iter().map(|(e, k)| (edge_key(p, e), *k)).collect(),
        verts: s
            .verts
            .iter()
            .filter(|(v, _)| (**v as usize) < p.verts.len())
            .map(|(v, k)| (key(p.verts[*v as usize]), *k))
            .collect(),
    }
}

fn sharp_of(p: &Poly, st: &StoredSharp) -> Sharpness {
    let mut s = Sharpness::default();
    if st.edges.is_empty() && st.verts.is_empty() {
        return s;
    }
    for e in p.edge_faces().keys() {
        if let Some(k) = st.edges.get(&edge_key(p, e)) {
            s.edges.insert(*e, *k);
        }
    }
    for (i, v) in p.verts.iter().enumerate() {
        if let Some(k) = st.verts.get(&key(*v)) {
            s.verts.insert(i as u32, *k);
        }
    }
    // Nothing found where it was, but the same cage: Lamynus moved the object. Take them by index.
    if s.is_empty()
        && let Some((sig, by)) = &st.by_index
        && *sig == signature(p)
    {
        let ef = p.edge_faces();
        s.edges = by.edges.iter().filter(|(e, _)| ef.contains_key(e)).map(|(e, k)| (*e, *k)).collect();
        s.verts = by.verts.iter().filter(|(v, _)| (**v as usize) < p.verts.len()).map(|(v, k)| (*v, *k)).collect();
    }
    s
}

/// Edge and vertex sharpness of this object (found again by position).
pub fn sharpness(id: &str, p: &Poly) -> Sharpness {
    let st = with_state(|s| s.creases.get(id).cloned().unwrap_or_default());
    sharp_of(p, &st)
}

/// Creased edges of this object (any sharpness).
pub fn creases(id: &str, p: &Poly) -> BTreeSet<Edge> {
    sharpness(id, p).edges.into_keys().collect()
}

/// Replace the sharpness stored for this object.
pub fn set_sharpness(id: &str, p: &Poly, s: &Sharpness) {
    let st = stored_of(p, s);
    with_state(|state| {
        if st.edges.is_empty() && st.verts.is_empty() {
            state.creases.remove(id);
        } else {
            state.creases.insert(id.to_owned(), st);
        }
    });
}

// ---- cages as Lamynus stores them ------------------------------------------------------------------

thread_local! {
    /// The Lamynus running this step stores add-on cages as its own T-Spline cages (quads kept,
    /// creases kept with the object); an older Lamynus only takes triangle meshes.
    static HOST_CAGES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Points, edges and faces of one cage picked in Lamynus's own T-Spline selection.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct HostPicks {
    pub faces: BTreeSet<usize>,
    pub edges: BTreeSet<Edge>,
    pub verts: BTreeSet<u32>,
}

impl HostPicks {
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty() && self.edges.is_empty() && self.verts.is_empty()
    }
}

thread_local! {
    /// This step's Lamynus cage picks, by object id.
    static HOST_PICKS: std::cell::RefCell<BTreeMap<String, HostPicks>> = const { std::cell::RefCell::new(BTreeMap::new()) };
    /// Cage picks to show in Lamynus once the command finishes, by object id.
    static OUT_SUB: std::cell::RefCell<BTreeMap<String, Vec<lamynus_addon_abi::session::SubPick>>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

fn set_host_picks(e: &Event) {
    let mut all = BTreeMap::new();
    if host_cages() {
        for s in &e.selection {
            let mut h = HostPicks::default();
            for p in &s.sub {
                if let Some(f) = p.face {
                    h.faces.insert(f);
                } else if let Some(v) = p.vertex {
                    h.verts.insert(v as u32);
                } else if let Some([a, b]) = p.ends {
                    h.edges.insert(edge(a as u32, b as u32));
                }
            }
            if !h.is_empty() {
                all.insert(s.id.clone(), h);
            }
        }
    }
    HOST_PICKS.with(|p| *p.borrow_mut() = all);
}

/// What Lamynus's T-Spline selection holds on this object (empty on an older Lamynus).
pub fn host_picks(id: &str) -> HostPicks {
    HOST_PICKS.with(|p| p.borrow().get(id).cloned().unwrap_or_default())
}

/// Show these points, edges and faces selected in Lamynus when the command finishes.
pub fn show_picks(id: &str, h: &HostPicks) {
    use lamynus_addon_abi::session::SubPick;
    let mut v: Vec<SubPick> = h.faces.iter().map(|f| SubPick { face: Some(*f), ..Default::default() }).collect();
    v.extend(h.edges.iter().map(|e| SubPick { ends: Some([e.0 as usize, e.1 as usize]), ..Default::default() }));
    v.extend(h.verts.iter().map(|x| SubPick { vertex: Some(*x as usize), ..Default::default() }));
    OUT_SUB.with(|o| {
        o.borrow_mut().insert(id.to_owned(), v);
    });
}

thread_local! {
    /// SubD objects Lamynus shows smooth (their cage drawn over the smooth surface).
    static SMOOTH_IDS: std::cell::RefCell<BTreeSet<String>> = const { std::cell::RefCell::new(BTreeSet::new()) };
}

pub fn host_cages() -> bool {
    HOST_CAGES.with(|h| h.get())
}

pub use lamynus_addon_geom::subd::sharp::{sharp_from_json, sharp_json};

/// The cage of a selected SubD object: Lamynus's own T-Spline cage when it sends one (its quads,
/// and the creases saved with it, which become this object's creases), else its triangles
/// paired back into quads.
pub fn poly_of(s: &Selected) -> Option<Poly> {
    if let Some(Geo::Cage { vertices, faces, sharpness: sh, .. }) = &s.exact {
        let p = Poly { verts: vertices.clone(), faces: faces.clone() };
        SMOOTH_IDS.with(|ids| {
            let mut ids = ids.borrow_mut();
            if shown_smooth(s) { ids.insert(s.id.clone()) } else { ids.remove(&s.id) }
        });
        // Undo, reload and host-side edits can all invalidate the last add-on operation.
        let stored = sh.as_ref().map(|v| sharp_from_json(v, &p)).unwrap_or_default();
        set_sharpness(&s.id, &p, &stored);
        return Some(p);
    }
    s.mesh
        .as_ref()
        .filter(|m| !m.triangles.is_empty())
        .map(|m| Poly::from_mesh(&Mesh { vertices: m.vertices.clone(), triangles: m.triangles.clone() }))
}

/// Whether a selected cage is shown smooth (Lamynus's T-Spline cage with `smooth`).
pub fn shown_smooth(s: &Selected) -> bool {
    matches!(&s.exact, Some(Geo::Cage { smooth: true, .. }))
}

/// The object for cage `p` (already finalized): a T-Spline cage on an Lamynus that takes them,
/// else its triangles.
pub fn cage_geo(p: &Poly, s: &Sharpness, name: &str, smooth: bool) -> Geo {
    if host_cages() {
        Geo::Cage {
            name: name.to_owned(),
            vertices: p.verts.clone(),
            faces: p.faces.clone(),
            sharpness: (!s.is_empty()).then(|| sharp_json(s)),
            smooth,
            layer: None,
        }
    } else {
        p.to_mesh().geo(name, None, None)
    }
}

// ---- shared ----------------------------------------------------------------------------------

fn levels(e: &Event) -> usize {
    e.number("sd_levels", 0.0).round().clamp(0.0, 4.0) as usize
}

/// The cage wound consistently, outward when it is closed.
pub fn finalize(p: &Poly) -> Poly {
    let p = p.oriented();
    // Closed: every edge has two faces (oriented() made them run opposite ways).
    let closed = p.is_closed();
    if !closed {
        return p;
    }
    let volume: f64 = p
        .faces
        .iter()
        .map(|f| {
            (1..f.len().saturating_sub(1))
                .map(|k| {
                    let (a, b, c) = (p.verts[f[0] as usize], p.verts[f[k] as usize], p.verts[f[k + 1] as usize]);
                    dot(a, cross(b, c))
                })
                .sum::<f64>()
        })
        .sum::<f64>()
        / 6.0;
    if volume < -1e-12 { p.flipped() } else { p }
}

/// A cage as the result: smoothed `levels` times (0: the cage itself).
fn out_geo(p: &Poly, levels: usize, name: &str, creased: &BTreeSet<Edge>) -> Geo {
    out_geo_sharp(p, levels, name, &Sharpness::hard(creased.iter().copied()))
}

/// [`out_geo`] with semi-sharp creases and corners.
fn out_geo_sharp(p: &Poly, levels: usize, name: &str, s: &Sharpness) -> Geo {
    let p = finalize(p);
    if host_cages() {
        // Lamynus shows the smooth surface with the cage over it and keeps the cage editable
        // (T-Splines smooth mode), so a new object always starts smooth.
        let _ = levels;
        return cage_geo(&p, s, name, true);
    }
    let m = if levels == 0 {
        p.to_mesh()
    } else {
        finalize(&sharpen::subdivide(&p, levels, s)).to_mesh()
    };
    m.geo(name, None, None)
}

fn curves(e: &Event) -> Vec<&Selected> {
    e.selection
        .iter()
        .filter(|s| s.kind == "curve" && s.points.len() >= 2)
        .collect()
}

/// The SubD object: the first selected mesh that is not a stone.
fn target(e: &Event) -> Option<(&Selected, Poly)> {
    e.selection
        .iter()
        .filter(|s| s.gem.is_none() && s.kind != "curve")
        .find_map(|s| poly_of(s).map(|p| (s, p)))
}

/// The selected faces' outlines (shown while a command runs).
fn highlight(p: &Poly, faces: &BTreeSet<usize>) -> Vec<Geo> {
    faces
        .iter()
        .map(|&f| {
            let c = p.face_center(f);
            // Drawn slightly inside each face so neighbours stay apart.
            Geo::Polyline {
                points: p.faces[f]
                    .iter()
                    .map(|&i| add(c, scale(sub(p.verts[i as usize], c), 0.9)))
                    .collect(),
                closed: true,
            }
        })
        .collect()
}

fn wire(p: &Poly) -> Vec<Geo> {
    p.edge_faces()
        .keys()
        .map(|e| Geo::Line {
            start: p.verts[e.0 as usize],
            end: p.verts[e.1 as usize],
        })
        .collect()
}

fn ask_target(label: &str) -> Reply {
    Reply::ask(format!("{label}: select the SubD object, Enter"), json!({})).want(Want::Objects)
}

/// Replace the SubD object `old` by `p` (and keep `faces` selected on the result); its
/// creases follow the edit as `how` says.
fn commit(
    id: &str,
    old: &Poly,
    p: &Poly,
    how: Carry,
    faces: Option<BTreeSet<usize>>,
    label: &str,
    what: String,
) -> Reply {
    let sh = ts::carry(old, &sharpness(id, old), p, &how);
    commit_sharp(id, p, &sh, faces, label, what)
}

/// Replace the SubD object by `p` with exactly the sharpness `sh`.
fn commit_sharp(
    id: &str,
    p: &Poly,
    sh: &Sharpness,
    faces: Option<BTreeSet<usize>>,
    label: &str,
    what: String,
) -> Reply {
    set_sharpness(id, p, sh);
    with_state(|s| s.smooth.remove(id));
    let mut r = Reply::finish(Vec::new()).say(format!("{label}: {what}"));
    let fin = finalize(p);
    // The stored selection refers to the new cage as Lamynus will give it back (as it is on an Lamynus
    // that keeps cages; else faces of five or more sides come back split, then the selection is
    // dropped). A cage shown smooth stays smooth.
    let (geo, back) = if host_cages() {
        (cage_geo(&fin, sh, "SubD", SMOOTH_IDS.with(|s| s.borrow().contains(id))), fin.clone())
    } else {
        let mesh = fin.to_mesh();
        let back = Poly::from_mesh(&mesh);
        (mesh.geo("SubD", None, None), back)
    };
    r.replace.push(Replacement { id: id.to_owned(), geo });
    let keep = if back.faces.len() == fin.faces.len() {
        faces.unwrap_or_default()
    } else {
        BTreeSet::new()
    };
    set_selected(id, &back, keep);
    r
}

/// A whole-object edit (no options): Enter applies.
fn whole(
    e: &Event,
    label: &str,
    how: Carry,
    f: impl Fn(&Poly, &BTreeSet<usize>) -> Result<Poly, String>,
) -> Reply {
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let faces = selected_faces(&s.id, &p);
    match f(&p, &faces) {
        Ok(q) if matches!(e.input, Input::Enter) => {
            commit(&s.id, &p, &q, how.clone(), None, label, format!("{} faces", q.faces.len()))
        }
        Ok(q) => Reply::ask(
            format!("{label}: {} faces. Enter to apply", q.faces.len()),
            json!({}),
        )
        .want(Want::Objects)
        .preview(wire(&q)),
        Err(w) => ask_target(label).refuse(format!("{label}: {w}")),
    }
}

fn plane_frame(e: &Event, at: Vec3) -> Frame {
    Frame::new(at, e.plane.normal(), e.plane.x)
}

// ---- primitives ------------------------------------------------------------------------------

/// A cylinder or cone cage: `sides` around, `rows` up, n-gon caps (a point tip when `top` ≈ 0).
pub fn cylinder_cage(f: &Frame, r: f64, top: f64, h: f64, sides: usize, rows: usize) -> Poly {
    let mut rings: Vec<Vec<Vec3>> = (0..=rows)
        .map(|k| {
            let t = k as f64 / rows as f64;
            let rr = r + (top - r) * t;
            (0..sides)
                .map(|i| {
                    let a = TAU * i as f64 / sides as f64;
                    f.point([rr * a.cos(), rr * a.sin(), h * t])
                })
                .collect()
        })
        .collect();
    let pointed = top < 1e-9;
    if pointed {
        rings.pop();
    }
    let mut p = subd::grid(&rings, false, true);
    let n = sides as u32;
    // Bottom cap (faces down), top cap or tip.
    p.faces.push((0..n).rev().collect());
    let last = (rings.len() as u32 - 1) * n;
    if pointed {
        p.verts.push(f.point([0.0, 0.0, h]));
        let tip = (p.verts.len() - 1) as u32;
        for i in 0..n {
            p.faces.push(vec![last + i, last + (i + 1) % n, tip]);
        }
    } else {
        p.faces.push((0..n).map(|i| last + i).collect());
    }
    p
}

pub fn torus_cage(f: &Frame, big: f64, small: f64, nu: usize, nv: usize) -> Poly {
    let rows: Vec<Vec<Vec3>> = (0..nu)
        .map(|i| {
            let a = TAU * i as f64 / nu as f64;
            (0..nv)
                .map(|j| {
                    let b = TAU * j as f64 / nv as f64;
                    let r = big + small * b.cos();
                    f.point([r * a.cos(), r * a.sin(), small * b.sin()])
                })
                .collect()
        })
        .collect();
    subd::grid(&rows, true, true)
}

pub fn sphere_cage(f: &Frame, r: f64, n: usize) -> Poly {
    let mut c = subd::box_cage([-1.0; 3], [1.0; 3], [n, n, n]);
    for v in &mut c.verts {
        *v = f.point(scale(unit(*v), r));
    }
    c
}

// ---- from curves and surfaces ----------------------------------------------------------------

fn resample(points: &[Vec3], closed: bool, n: usize) -> Vec<Vec3> {
    lamynus_surfaces::resample(points, closed, n)
}

fn pipe(e: &Event) -> Reply {
    let sides = e.number("sd_sides", 8.0).round().clamp(3.0, 64.0) as usize;
    let stations = e.number("sd_stations", 12.0).round().clamp(2.0, 400.0) as usize;
    let lv = levels(e);
    let flow = Flow::new("SubD Pipe").number("Radius", 1.0);
    flow.step(e, &|_, _| Show::default(), &|c| {
        let r = c.n(0).unwrap();
        let cs = curves(e);
        let cv = cs.first().ok_or("select a curve")?;
        let pts = resample(
            &cv.points,
            cv.closed,
            if cv.closed { stations } else { stations + 1 },
        );
        let path = Path::new(&pts, cv.closed).ok_or("curve")?;
        let rows: Vec<Vec<Vec3>> = pts
            .iter()
            .map(|&q| {
                let f = path.frame(path.closest(q), Some(e.plane.normal()));
                (0..sides)
                    .map(|i| {
                        let a = TAU * i as f64 / sides as f64;
                        add(q, add(scale(f.y, r * a.cos()), scale(f.z, r * a.sin())))
                    })
                    .collect()
            })
            .collect();
        let mut p = subd::grid(&rows, cv.closed, true);
        if !cv.closed {
            // Quad caps round a centre point (Clayoo's Polygonal cap): Lamynus cages are quads.
            let n = sides as u32;
            let last = (rows.len() as u32 - 1) * n;
            let centre = |row: &Vec<Vec3>| {
                let k = row.len() as f64;
                row.iter().fold([0.0; 3], |a, q| add(a, scale(*q, 1.0 / k)))
            };
            let (c0, c1) = (centre(&rows[0]), centre(rows.last().expect("rows")));
            crate::clay_primitives::cap(&mut p, 0, n, c0, "polygonal", false);
            crate::clay_primitives::cap(&mut p, last, n, c1, "polygonal", true);
        }
        Ok(
            Reply::finish(vec![out_geo(&p, lv, "SubD pipe", &BTreeSet::new())])
                .say(format!("SubD Pipe: {} faces", p.faces.len())),
        )
    })
}

/// A cage on a NURBS surface: its points on a `nu` × `nv` grid.
fn surface_cage(g: &Geo, nu: usize, nv: usize) -> Option<Poly> {
    let s = Srf::of(g)?;
    let rows = fit::grid(&s, nu, nv);
    let closed_u = rows
        .iter()
        .zip(rows.last())
        .all(|_| dist(rows[0][nv / 2], rows[nu - 1][nv / 2]) < 1e-6);
    let closed_v = dist(rows[nu / 2][0], rows[nu / 2][nv - 1]) < 1e-6;
    let mut rows = rows;
    if closed_u {
        rows.pop();
    }
    if closed_v {
        for r in &mut rows {
            r.pop();
        }
    }
    Some(subd::grid(&rows, closed_u, closed_v))
}

/// A cage made of a NURBS surface's control points, one point per control point; a closed
/// (or periodic) direction drops the points that repeat its start.
pub fn control_net_cage(g: &Geo) -> Option<Poly> {
    let Geo::Surface { degree, size, points, .. } = g else { return None };
    let (nu, nv) = (size[0], size[1]);
    if nu < 2 || nv < 2 || points.len() != nu * nv {
        return None;
    }
    let mut rows: Vec<Vec<Vec3>> = (0..nu).map(|i| points[i * nv..(i + 1) * nv].to_vec()).collect();
    let tol = 1e-7 * rows.iter().flatten().map(|p| norm(*p)).fold(1.0, f64::max);
    let same_rows = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).all(|(x, y)| dist(*x, *y) <= tol);
    // How many end rows repeat the first ones (1 when closed, the degree when periodic).
    let repeat = |rows: &Vec<Vec<Vec3>>, d: usize| -> usize {
        (1..=d.max(1)).rev().find(|&k| k < rows.len() && (0..k).all(|i| same_rows(&rows[i], &rows[rows.len() - k + i]))).unwrap_or(0)
    };
    let ku = repeat(&rows, degree[0]);
    rows.truncate(rows.len() - ku);
    let mut cols = transpose_rows(&rows);
    let kv = repeat(&cols, degree[1]);
    cols.truncate(cols.len() - kv);
    let rows = transpose_rows(&cols);
    if rows.len() < 2 || rows[0].len() < 2 {
        return None;
    }
    Some(subd::grid(&rows, ku > 0, kv > 0))
}

fn transpose_rows(rows: &[Vec<Vec3>]) -> Vec<Vec<Vec3>> {
    if rows.is_empty() {
        return Vec::new();
    }
    (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j]).collect()).collect()
}

fn from_surface_command(e: &Event) -> Reply {
    let (label, cmd) = match e.command.as_str() {
        SWEEP1 => ("SubD Sweep 1 Rail", lamynus_surfaces::SWEEP1),
        SWEEP2 => ("SubD Sweep 2 Rails", lamynus_surfaces::SWEEP2),
        _ => ("SubD Loft", lamynus_surfaces::LOFT),
    };
    let stations = e.number("sd_stations", 12.0).round().clamp(2.0, 200.0) as usize;
    let around = e.number("sd_points", 8.0).round().clamp(3.0, 200.0) as usize;
    let lv = levels(e);
    // The Surface menu builds the NURBS; the cage samples it.
    let ev = Event {
        command: cmd.to_owned(),
        input: Input::Enter,
        state: serde_json::Value::Null,
        plane: e.plane,
        selection: e.selection.clone(),
        pick: None,
        settings: BTreeMap::new(),
    };
    let made = <lamynus_surfaces::Surfaces as Interactive>::step(&ev)
        .ok()
        .filter(|r| r.done)
        .and_then(|r| r.create.into_iter().next());
    let Some(g) = made else {
        let r = Reply::ask(
            format!("{label}: select the curves (as for the Surface command), Enter"),
            json!({}),
        )
        .want(Want::Objects);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: those curves do not make a surface"))
        } else {
            r
        };
    };
    let Some(p) = surface_cage(&g, stations + 1, around + 1) else {
        return Reply::ask(label, json!({})).refuse("surface");
    };
    if !matches!(e.input, Input::Enter) {
        return Reply::ask(
            format!("{label}: {} cage faces. Enter to create", p.faces.len()),
            json!({}),
        )
        .want(Want::Objects)
        .preview(wire(&p));
    }
    Reply::finish(vec![out_geo(&p, lv, label, &BTreeSet::new())])
        .say(format!("{label}: {} cage faces", p.faces.len()))
}

fn revolve(e: &Event) -> Reply {
    let sides = e.number("sd_sides", 8.0).round().clamp(3.0, 64.0) as usize;
    let points = e.number("sd_points", 8.0).round().clamp(2.0, 200.0) as usize;
    let lv = levels(e);
    let flow = Flow::new("SubD Revolve")
        .point("Start of the axis")
        .point("End of the axis");
    flow.step(e, &|_, _| Show::default(), &|c| {
        let (o, b) = (c.p(0).unwrap(), c.p(1).unwrap());
        let ax = sub(b, o);
        if norm(ax) < 1e-9 {
            return Err("pick two points for the axis".into());
        }
        let cv = curves(e)
            .into_iter()
            .next()
            .ok_or("select the profile curve")?;
        let prof = resample(&cv.points, cv.closed, points);
        let rows: Vec<Vec<Vec3>> = (0..sides)
            .map(|i| {
                let m = rotation(o, ax, TAU * i as f64 / sides as f64);
                prof.iter()
                    .map(|&q| lamynus_addon_abi::session::apply(&m, q))
                    .collect()
            })
            .collect();
        let p = subd::grid(&rows, true, cv.closed);
        Ok(
            Reply::finish(vec![out_geo(&p, lv, "SubD revolve", &BTreeSet::new())])
                .say(format!("SubD Revolve: {} faces", p.faces.len())),
        )
    })
}

fn from_curve(e: &Event) -> Reply {
    let thick = e.number("sd_thickness", 1.0);
    let points = e.number("sd_points", 8.0).round().clamp(3.0, 200.0) as usize;
    let lv = levels(e);
    let flow = Flow::new("SubD from Curve");
    flow.step(e, &|_, _| Show::default(), &|_| {
        let n = e.plane.normal();
        let mut out = Vec::new();
        for cv in curves(e) {
            let pts = resample(&cv.points, cv.closed, points);
            let p = if cv.closed {
                // A plate: the outline as one face each side, joined by the rim.
                let lo: Vec<Vec3> = pts.iter().map(|&q| sub(q, scale(n, thick / 2.0))).collect();
                let hi: Vec<Vec3> = pts.iter().map(|&q| add(q, scale(n, thick / 2.0))).collect();
                let mut g = subd::grid(&[lo, hi], false, true);
                let k = points as u32;
                g.faces.push((0..k).rev().collect());
                g.faces.push((0..k).map(|i| k + i).collect());
                if g.to_mesh().volume() < 0.0 {
                    g.flipped()
                } else {
                    g
                }
            } else {
                // A ribbon standing on the curve.
                subd::grid(
                    &[
                        pts.clone(),
                        pts.iter().map(|&q| add(q, scale(n, thick))).collect(),
                    ],
                    false,
                    false,
                )
            };
            out.push(out_geo(&p, lv, "SubD from curve", &BTreeSet::new()));
        }
        if out.is_empty() {
            return Err("select curves".into());
        }
        let k = out.len();
        Ok(Reply::finish(out).say(format!("SubD from Curve: {k} objects")))
    })
}

fn from_two_curves(e: &Event) -> Reply {
    let rows_n = e.number("sd_stations", 4.0).round().clamp(1.0, 200.0) as usize;
    let points = e.number("sd_points", 8.0).round().clamp(2.0, 200.0) as usize;
    let lv = levels(e);
    let flow = Flow::new("SubD from 2 Curves");
    flow.step(e, &|_, _| Show::default(), &|_| {
        let cs = curves(e);
        if cs.len() != 2 {
            return Err("select two curves".into());
        }
        let a = resample(&cs[0].points, cs[0].closed, points);
        let mut b = resample(&cs[1].points, cs[1].closed, points);
        if !cs[0].closed && dist(a[0], b[0]) > dist(a[0], b[points - 1]) {
            b.reverse();
        }
        let rows: Vec<Vec<Vec3>> = (0..=rows_n)
            .map(|k| {
                let t = k as f64 / rows_n as f64;
                a.iter()
                    .zip(&b)
                    .map(|(p, q)| add(*p, scale(sub(*q, *p), t)))
                    .collect()
            })
            .collect();
        let p = subd::grid(&rows, false, cs[0].closed && cs[1].closed);
        Ok(Reply::finish(vec![out_geo(
            &p,
            lv,
            "SubD from 2 curves",
            &BTreeSet::new(),
        )])
        .say(format!("SubD from 2 Curves: {} faces", p.faces.len())))
    })
}

fn from_nurbs(e: &Event) -> Reply {
    let nu = e.number("sd_stations", 8.0).round().clamp(2.0, 200.0) as usize;
    let nv = e.number("sd_points", 8.0).round().clamp(2.0, 200.0) as usize;
    let lv = levels(e);
    let flow = Flow::new("SubD from Surface");
    flow.step(e, &|_, _| Show::default(), &|_| {
        let out: Vec<Geo> = e
            .selection
            .iter()
            .filter_map(|s| s.exact.as_ref())
            // T-Splines tsConvert: the cage is the surface's own control points (a plane
            // straight from Plane stays 4 points); TSClayRebuild then sets the density.
            .filter_map(|g| control_net_cage(g).or_else(|| surface_cage(g, nu + 1, nv + 1)))
            .map(|p| out_geo(&p, lv, "SubD from surface", &BTreeSet::new()))
            .collect();
        if out.is_empty() {
            return Err("select NURBS surfaces".into());
        }
        let k = out.len();
        Ok(Reply::finish(out).say(format!("SubD from Surface: {k} objects")))
    })
}

fn from_mesh(e: &Event) -> Reply {
    let lv = levels(e);
    let flow = Flow::new(if e.command == FROM_MESH {
        "SubD from Mesh"
    } else {
        "SubD from T-Splines"
    });
    flow.step(e, &|_, _| Show::default(), &|_| {
        let (s, p) = target(e).ok_or("select a mesh")?;
        let p = p.welded(1e-7);
        let mut r = Reply::finish(Vec::new()).say(format!(
            "SubD from Mesh: {} faces ({} quads)",
            p.faces.len(),
            p.faces.iter().filter(|f| f.len() == 4).count()
        ));
        r.replace.push(Replacement {
            id: s.id.clone(),
            geo: out_geo(&p, lv, "SubD", &BTreeSet::new()),
        });
        Ok(r)
    })
}

/// Rows of a cage that is one regular grid of quads (open in both directions), if it is.
pub fn grid_rows(p: &Poly) -> Option<Vec<Vec<Vec3>>> {
    if p.faces.iter().any(|f| f.len() != 4) {
        return None;
    }
    let ef = p.edge_faces();
    let mut adj: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for e in ef.keys() {
        adj.entry(e.0).or_default().insert(e.1);
        adj.entry(e.1).or_default().insert(e.0);
    }
    let naked: BTreeSet<Edge> = p.naked_edges().into_iter().collect();
    // A corner: two edges, both naked.
    let corner = *adj.iter().find(|(_, n)| n.len() == 2)?.0;
    let nb: Vec<u32> = adj[&corner].iter().copied().collect();
    let walk = |from: u32, toward: u32| -> Vec<u32> {
        let mut line = vec![from, toward];
        loop {
            let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
            let next = adj[&b]
                .iter()
                .copied()
                .find(|&c| c != a && naked.contains(&edge(b, c)) && !line.contains(&c));
            match next {
                Some(c) if adj[&b].len() == 3 => line.push(c),
                _ => break,
            }
        }
        line
    };
    let first_row = walk(corner, nb[0]);
    let first_col = walk(corner, nb[1]);
    let (nu, nv) = (first_col.len(), first_row.len());
    if nu * nv != p.verts.len() {
        return None;
    }
    // Fill the grid row by row through the quads.
    let mut g: Vec<Vec<u32>> = vec![first_row];
    for i in 1..nu {
        let prev = g[i - 1].clone();
        let mut row = vec![first_col[i]];
        for j in 1..nv {
            let (a, b, c) = (prev[j - 1], prev[j], row[j - 1]);
            let f = ef
                .get(&edge(a, b))?
                .iter()
                .copied()
                .find(|&f| p.faces[f].contains(&c))?;
            let d = *p.faces[f].iter().find(|&&x| x != a && x != b && x != c)?;
            row.push(d);
        }
        g.push(row);
    }
    Some(
        g.into_iter()
            .map(|r| r.into_iter().map(|i| p.verts[i as usize]).collect())
            .collect(),
    )
}

fn to_nurbs(e: &Event) -> Reply {
    let flow = Flow::new("SubD to NURBS");
    flow.step(e, &|_, _| Show::default(), &|_| {
        let (s, p) = target(e).ok_or("select a SubD object")?;
        // A regular grid of quads is a uniform bicubic B-spline with the cage as control
        // net, which is what Catmull–Clark converges to.
        let rows = grid_rows(&p.welded(1e-7)).ok_or("only a cage that is one open grid of quads converts to one NURBS surface; use Subdivision Level for others")?;
        let g = fit::surface_on_grid(&rows, [3, 3]).ok_or("surface")?;
        let mut r = Reply::finish(vec![g]).say(format!("SubD to NURBS: {} × {} control points", rows.len(), rows[0].len()));
        if e.flag("sd_delete_input", false) {
            r.delete.push(s.id.clone());
        }
        Ok(r)
    })
}

/// Library shapes: outlines extruded into cages (smoothed into soft shapes).
pub fn library_shape(kind: &str, size: f64, thick: f64, f: &Frame) -> Poly {
    let n = 12;
    let outline: Vec<[f64; 2]> = (0..n)
        .map(|k| {
            let t = TAU * k as f64 / n as f64;
            match kind {
                "heart" => {
                    let (x, y) = (
                        16.0 * t.sin().powi(3),
                        13.0 * t.cos()
                            - 5.0 * (2.0 * t).cos()
                            - 2.0 * (3.0 * t).cos()
                            - (4.0 * t).cos(),
                    );
                    [x / 34.0 * size, y / 34.0 * size]
                }
                "teardrop" => [
                    size / 2.0 * t.cos() * (1.0 - t.sin()) * 0.7,
                    size / 2.0 * t.sin(),
                ],
                "leaf" => [
                    size / 2.0 * t.cos(),
                    size / 4.0 * t.sin() * (1.0 - 0.3 * t.cos()),
                ],
                "star" => {
                    let r = if k % 2 == 0 { size / 2.0 } else { size / 4.5 };
                    [r * t.cos(), r * t.sin()]
                }
                _ => [size / 2.0 * t.cos(), size / 2.0 * t.sin()],
            }
        })
        .collect();
    let lo: Vec<Vec3> = outline
        .iter()
        .map(|q| f.point([q[0], q[1], -thick / 2.0]))
        .collect();
    let hi: Vec<Vec3> = outline
        .iter()
        .map(|q| f.point([q[0], q[1], thick / 2.0]))
        .collect();
    let mid: Vec<Vec3> = outline
        .iter()
        .map(|q| f.point([q[0] * 1.08, q[1] * 1.08, 0.0]))
        .collect();
    let mut g = subd::grid(&[lo, mid, hi], false, true);
    let k = n as u32;
    g.faces.push((0..k).rev().collect());
    g.faces.push((0..k).map(|i| 2 * k + i).collect());
    if g.to_mesh().volume() < 0.0 {
        g.flipped()
    } else {
        g
    }
}

/// The point at grid parameter (s, t) ∈ [0, 1]² on the cage net, bilinear between rows and
/// columns: resampling keeps the net's own shape (a plane stays flat).
fn net_point(rows: &[Vec<Vec3>], s: f64, t: f64) -> Vec3 {
    let (nu, nv) = (rows.len(), rows[0].len());
    let (fu, fv) = (s * (nu - 1) as f64, t * (nv - 1) as f64);
    let (i, j) = ((fu.floor() as usize).min(nu - 2), (fv.floor() as usize).min(nv - 2));
    let (a, b) = (fu - i as f64, fv - j as f64);
    let lerp = |p: Vec3, q: Vec3, k: f64| add(p, scale(sub(q, p), k));
    lerp(lerp(rows[i][j], rows[i][j + 1], b), lerp(rows[i + 1][j], rows[i + 1][j + 1], b), a)
}

/// The net resampled to `u` × `v` points, evenly by length along each direction.
pub fn rebuild_rows(rows: &[Vec<Vec3>], u: usize, v: usize) -> Vec<Vec<Vec3>> {
    let along = |pts: Vec<Vec3>| -> Vec<f64> {
        let mut d = vec![0.0];
        for k in 1..pts.len() {
            d.push(d[k - 1] + dist(pts[k - 1], pts[k]));
        }
        let total = d.last().copied().unwrap_or(0.0).max(1e-12);
        d.into_iter().map(|x| x / total).collect()
    };
    let su = along(rows.iter().map(|r| r[r.len() / 2]).collect());
    let sv = along(rows[rows.len() / 2].clone());
    // Length fraction → grid parameter.
    let param = |fr: &[f64], x: f64| -> f64 {
        let n = fr.len() - 1;
        let k = (0..n).find(|&k| x <= fr[k + 1]).unwrap_or(n - 1);
        let span = (fr[k + 1] - fr[k]).max(1e-12);
        (k as f64 + ((x - fr[k]) / span).clamp(0.0, 1.0)) / n as f64
    };
    (0..u)
        .map(|i| {
            let s = param(&su, i as f64 / (u - 1) as f64);
            (0..v).map(|j| net_point(rows, s, param(&sv, j as f64 / (v - 1) as f64))).collect()
        })
        .collect()
}

/// TSClay Rebuild (Rhino Rebuild for the cage): the selected TSClay object's point grid is
/// rebuilt to U × V points. Works on cages that are one grid of quads (from a surface, a
/// plane, a loft …).
fn rebuild(e: &Event) -> Reply {
    let label = "Rebuild";
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) { r.refuse("Rebuild: select a TSClay object") } else { r };
    };
    let Some(rows) = grid_rows(&p) else {
        return Reply::ask(label, json!({})).refuse(
            "Rebuild: this TSClay object is not one open grid of points (use Subdivide / Insert Point on it)",
        );
    };
    let (u0, v0) = (rows.len(), rows[0].len());
    let flow = Flow::new(label)
        .num("U", u0 as f64)
        .num("V", v0 as f64)
        .number("Enter to rebuild (type U= / V= for the point counts)", 1.0);
    let counts = |c: &Collected| -> (usize, usize) {
        let k = |name: &str, d: usize| {
            let x = c.num(&flow, name);
            if x.is_finite() && x >= 2.0 { (x.round() as usize).min(200) } else { d }
        };
        (k("U", u0), k("V", v0))
    };
    let make = |c: &Collected| -> Poly {
        let (u, v) = counts(c);
        subd::grid(&rebuild_rows(&rows, u, v), false, false)
    };
    flow.step(
        e,
        &|c, _| Show { geo: wire(&make(c)), ..Default::default() },
        &|c| {
            let q = make(c);
            let (u, v) = counts(c);
            Ok(commit(&s.id, &p, &q, Carry::Position, None, label, format!("{u} × {v} points")))
        },
    )
}

#[allow(dead_code)]
fn library(e: &Event) -> Reply {
    let kind = e.text("sd_library", "heart").to_owned();
    let size = e.number("sd_library_size", 10.0);
    let thick = e.number("sd_thickness", 3.0);
    let lv = levels(e).max(2);
    let flow = Flow::new("SubD Library")
        .no_selection()
        .point("Where to place it");
    flow.step(
        e,
        &|_, h| Show {
            geo: h
                .map(|p| wire(&library_shape(&kind, size, thick, &plane_frame(e, p))))
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            Ok(Reply::finish(vec![out_geo(
                &library_shape(&kind, size, thick, &plane_frame(e, c.p(0).unwrap())),
                lv,
                &format!("SubD {kind}"),
                &BTreeSet::new(),
            )])
            .say(format!("SubD Library: {kind} {} mm", fmt(size))))
        },
    )
}

// ---- edits -----------------------------------------------------------------------------------

/// The faces an edit works on: the stored selection, else the face picked at `p`.
fn work_faces(id: &str, poly: &Poly, pick: Option<Vec3>, e: &Event) -> BTreeSet<usize> {
    let sel = selected_faces(id, poly);
    if !sel.is_empty() {
        return sel;
    }
    pick.and_then(|p| poly.pick_face(p, e.plane.normal()))
        .into_iter()
        .collect()
}

/// Inset, Extrude, Collapse and Extract: on the selected faces, or on a picked face.
fn face_edit(e: &Event) -> Reply {
    if e.command == EXTRUDE && let Some(value) = e.settings.get(lamynus_addon_abi::session::CAGE_DRAG_MM) {
        let refuse = || ask_target("Extrude").refuse("Select faces and drag by a finite distance");
        let Ok(delta) = serde_json::from_value::<Vec3>(value.clone()) else { return refuse() };
        if !matches!(e.input, Input::Enter) || !delta.iter().all(|d| d.is_finite()) || norm(delta) < 1e-12 {
            return refuse();
        }
        let mut reply = Reply::finish(Vec::new());
        for item in &e.selection {
            let Some(p) = poly_of(item) else { continue };
            let faces = selected_faces(&item.id, &p);
            if faces.is_empty() { continue; }
            let (mut q, caps) = subd::extrude_faces(&p, &faces, 0.0);
            let mut copies = Vec::new();
            for (i, v) in p.face_verts(&faces).into_iter().enumerate() {
                let next = p.verts.len() + i;
                q.verts[next] = add(p.verts[v as usize], delta);
                copies.push((v, next as u32));
            }
            let edit = commit(&item.id, &p, &q, Carry::Index(copies), Some(caps), "Extrude", String::new());
            reply.replace.extend(edit.replace);
        }
        return if reply.replace.is_empty() { refuse() } else { reply };
    }
    let cmd = e.command.as_str();
    let label = match cmd {
        INSET => "Inset",
        EXTRUDE => "Extrude",
        COLLAPSE => "Collapse",
        _ => "Extract",
    };
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let sel = selected_faces(&s.id, &p);
    let mut flow = Flow::new(label);
    if sel.is_empty() {
        flow = flow.point("Pick the face (or select faces with the Selection commands first)");
    }
    flow = match cmd {
        INSET => flow.number("Inset amount (fraction of the face)", 0.25),
        EXTRUDE => flow.number("Distance", 1.0),
        _ => flow,
    };
    let make = |c: &Collected| -> Result<(Poly, BTreeSet<usize>), String> {
        let faces = work_faces(&s.id, &p, c.p(0), e);
        if faces.is_empty() {
            return Err("pick a face".into());
        }
        Ok(match cmd {
            INSET => subd::inset_faces(&p, &faces, c.n(0).unwrap_or(0.25), true),
            EXTRUDE => subd::extrude_faces(&p, &faces, c.n(0).unwrap_or(1.0)),
            COLLAPSE => {
                let vs = p.face_verts(&faces);
                let cen = scale(
                    vs.iter()
                        .fold([0.0; 3], |a, &v| add(a, p.verts[v as usize])),
                    1.0 / vs.len() as f64,
                );
                let mut q = p.clone();
                for &v in &vs {
                    q.verts[v as usize] = cen;
                }
                (q.without_faces(&faces).welded(1e-9), BTreeSet::new())
            }
            _ => (p.without_faces(&faces), faces),
        })
    };
    let show = |c: &Collected, h: Option<Vec3>| -> Show {
        let mut geo = highlight(&p, &sel);
        if sel.is_empty()
            && let Some(f) = c.p(0).or(h).and_then(|q| p.pick_face(q, e.plane.normal()))
        {
            geo.extend(highlight(&p, &BTreeSet::from([f])));
        }
        if let Ok((q, _)) = make(c) {
            geo.extend(wire(&q));
        }
        Show {
            geo,
            ..Default::default()
        }
    };
    flow.step(e, &show, &|c| {
        let (q, faces) = make(c)?;
        if cmd == EXTRACT {
            // The faces become their own object; the rest stays.
            let part = Poly {
                verts: p.verts.clone(),
                faces: faces.iter().map(|&f| p.faces[f].clone()).collect(),
            }
            .compacted();
            let mut r = commit(
                &s.id,
                &p,
                &q,
                Carry::Position,
                None,
                label,
                format!("{} faces extracted", faces.len()),
            );
            r.create
                .push(out_geo(&part, 0, "SubD extracted", &BTreeSet::new()));
            return Ok(r);
        }
        let n = q.faces.len();
        let how = match cmd {
            // The extruded faces move onto copies of their points (in point order).
            EXTRUDE => {
                let moved = p.face_verts(&work_faces(&s.id, &p, c.p(0), e));
                let base = p.verts.len() as u32;
                Carry::Index(moved.into_iter().enumerate().map(|(i, v)| (v, base + i as u32)).collect())
            }
            INSET => Carry::Index(vec![]),
            _ => Carry::Position,
        };
        Ok(commit(&s.id, &p, &q, how, Some(faces), label, format!("{n} faces")))
    })
}

fn item(e: &Event) -> Reply {
    let label = "Edit Item";
    let flow = Flow::new(label)
        .choice("Mode", &["Move", "Scale", "Rotate"], "Move")
        .point("Base point")
        .point("Target point (Scale/Rotate: a point at the new size / angle)");
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let faces = selected_faces(&s.id, &p);
    let verts: BTreeSet<u32> = if faces.is_empty() {
        (0..p.verts.len() as u32).collect()
    } else {
        p.face_verts(&faces)
    };
    let center = scale(
        verts
            .iter()
            .fold([0.0; 3], |a, &v| add(a, p.verts[v as usize])),
        1.0 / verts.len().max(1) as f64,
    );
    let make = |c: &Collected, to: Option<Vec3>| -> Option<Poly> {
        let (a, b) = (c.p(0)?, c.p(1).or(to)?);
        let mut q = p.clone();
        let n = e.plane.normal();
        for &v in &verts {
            let x = p.verts[v as usize];
            q.verts[v as usize] = match c.opt(&flow, "Mode") {
                "Scale" => {
                    let k = dist(b, center) / dist(a, center).max(1e-9);
                    add(center, scale(sub(x, center), k))
                }
                "Rotate" => {
                    let (u, w) = (sub(a, center), sub(b, center));
                    let ang = dot(cross(u, w), n).atan2(dot(u, w));
                    lamynus_addon_abi::session::apply(&rotation(center, n, ang), x)
                }
                _ => add(x, sub(b, a)),
            };
        }
        Some(q)
    };
    flow.step(
        e,
        &|c, h| {
            let mut g = highlight(&p, &faces);
            g.extend(make(c, h).map(|q| wire(&q)).unwrap_or_default());
            Show {
                geo: g,
                ..Default::default()
            }
        },
        &|c| {
            Ok(commit(
                &s.id,
                &p,
                &make(c, None).ok_or("pick two points")?,
                Carry::Index(vec![]),
                Some(faces.clone()),
                label,
                format!("{} vertices", verts.len()),
            ))
        },
    )
}

/// Split the faces in `sel` into quads around their centers; their edges get midpoints that
/// the neighbouring faces share.
pub fn divide_faces(p: &Poly, sel: &BTreeSet<usize>) -> (Poly, BTreeSet<usize>) {
    let mut out = p.clone();
    let mut mid: BTreeMap<Edge, u32> = BTreeMap::new();
    let split_edges: BTreeSet<Edge> = sel
        .iter()
        .flat_map(|&f| {
            let face = &p.faces[f];
            (0..face.len()).map(move |k| edge(face[k], face[(k + 1) % face.len()]))
        })
        .collect();
    for &e in &split_edges {
        out.verts.push(scale(
            add(p.verts[e.0 as usize], p.verts[e.1 as usize]),
            0.5,
        ));
        mid.insert(e, (out.verts.len() - 1) as u32);
    }
    let mut new_faces: Vec<Vec<u32>> = Vec::new();
    let mut new_sel = BTreeSet::new();
    for (i, face) in p.faces.iter().enumerate() {
        let n = face.len();
        if sel.contains(&i) {
            out.verts.push(p.face_center(i));
            let c = (out.verts.len() - 1) as u32;
            for k in 0..n {
                let (prev, cur, next) = (face[(k + n - 1) % n], face[k], face[(k + 1) % n]);
                new_sel.insert(new_faces.len());
                new_faces.push(vec![cur, mid[&edge(cur, next)], c, mid[&edge(prev, cur)]]);
            }
        } else {
            // Neighbours take the new midpoints into their outline.
            let mut g = Vec::new();
            for k in 0..n {
                let (a, b) = (face[k], face[(k + 1) % n]);
                g.push(a);
                if let Some(&m) = mid.get(&edge(a, b)) {
                    g.push(m);
                }
            }
            new_faces.push(g);
        }
    }
    out.faces = new_faces;
    (out, new_sel)
}

fn divide(e: &Event) -> Reply {
    whole(e, "Divide", Carry::Index(vec![]), |p, sel| {
        let all: BTreeSet<usize> = if sel.is_empty() {
            (0..p.faces.len()).collect()
        } else {
            sel.clone()
        };
        Ok(divide_faces(p, &all).0)
    })
}

fn split_sides(e: &Event) -> Reply {
    let label = "Split Sides";
    let flow = Flow::new(label)
        .number("Position along the edge (0–1)", 0.5)
        .point("Pick an edge of the ring to split");
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let make = |c: &Collected, h: Option<Vec3>| -> Option<Poly> {
        let ed = p.pick_edge(c.p(0).or(h)?, e.plane.normal())?;
        Some(subd::insert_loop(&p, ed, c.n(0).unwrap_or(0.5)))
    };
    flow.step(
        e,
        &|c, h| Show {
            geo: make(c, h).map(|q| wire(&q)).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let q = make(c, None).ok_or("pick an edge")?;
            let added = q.faces.len() - p.faces.len();
            Ok(commit(
                &s.id,
                &p,
                &q,
                Carry::Index(vec![]),
                None,
                label,
                format!("a new edge loop through {added} faces"),
            ))
        },
    )
}

/// Cut every face the plane crosses (through `a`, `b` and the CPlane normal) in two.
pub fn knife_cut(p: &Poly, a: Vec3, b: Vec3, up: Vec3) -> Poly {
    let n = unit(cross(sub(b, a), up));
    let side = |v: Vec3| dot(sub(v, a), n);
    let mut out = p.clone();
    let mut mid: BTreeMap<Edge, u32> = BTreeMap::new();
    let mut faces = Vec::new();
    for face in &p.faces {
        let k = face.len();
        let mut ring: Vec<(u32, f64)> = Vec::new();
        for i in 0..k {
            let (x, y) = (face[i], face[(i + 1) % k]);
            let (dx, dy) = (side(p.verts[x as usize]), side(p.verts[y as usize]));
            ring.push((x, dx));
            if (dx > 1e-12 && dy < -1e-12) || (dx < -1e-12 && dy > 1e-12) {
                let e = edge(x, y);
                let m = *mid.entry(e).or_insert_with(|| {
                    let t = dx / (dx - dy);
                    out.verts.push(add(
                        p.verts[x as usize],
                        scale(sub(p.verts[y as usize], p.verts[x as usize]), t),
                    ));
                    (out.verts.len() - 1) as u32
                });
                ring.push((m, 0.0));
            }
        }
        let cuts: Vec<usize> = ring
            .iter()
            .enumerate()
            .filter(|(_, (v, d))| d.abs() <= 1e-12 && !face.contains(v))
            .map(|(i, _)| i)
            .collect();
        if cuts.len() == 2 {
            let (i, j) = (cuts[0], cuts[1]);
            let f1: Vec<u32> = ring[i..=j].iter().map(|x| x.0).collect();
            let mut f2: Vec<u32> = ring[j..].iter().map(|x| x.0).collect();
            f2.extend(ring[..=i].iter().map(|x| x.0));
            faces.push(f1);
            faces.push(f2);
        } else {
            faces.push(ring.into_iter().map(|x| x.0).collect());
        }
    }
    out.faces = faces;
    out
}

fn knife(e: &Event) -> Reply {
    let label = "Knife";
    let flow = Flow::new(label)
        .point("Start of the cut")
        .point("End of the cut");
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    flow.step(
        e,
        &|c, h| Show {
            geo: match (c.p(0), h) {
                (Some(a), Some(b)) => wire(&knife_cut(&p, a, b, e.plane.normal())),
                _ => Vec::new(),
            },
            ..Default::default()
        },
        &|c| {
            let q = knife_cut(&p, c.p(0).unwrap(), c.p(1).unwrap(), e.plane.normal());
            let added = q.faces.len() - p.faces.len();
            Ok(commit(&s.id, &p, &q, Carry::Index(vec![]), None, label, format!("{added} faces cut")))
        },
    )
}

fn offset(e: &Event) -> Reply {
    let label = "Offset";
    let flow = Flow::new(label).number("Distance along the normals", 0.5);
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let faces = selected_faces(&s.id, &p);
    let make = |d: f64| -> Poly {
        let n = subd::vertex_normals(&p);
        let verts: BTreeSet<u32> = if faces.is_empty() {
            (0..p.verts.len() as u32).collect()
        } else {
            p.face_verts(&faces)
        };
        let mut q = p.clone();
        for &v in &verts {
            q.verts[v as usize] = add(p.verts[v as usize], scale(n[v as usize], d));
        }
        q
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: c.n(0).map(|d| wire(&make(d))).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            Ok(commit(
                &s.id,
                &p,
                &make(c.n(0).unwrap()),
                Carry::Index(vec![]),
                Some(faces.clone()),
                label,
                format!("{} mm", fmt(c.n(0).unwrap())),
            ))
        },
    )
}

/// The open border loops of a cage (vertex lists, in the faces' direction reversed).
pub fn border_loops(p: &Poly) -> Vec<Vec<u32>> {
    let filled = subd::fill_holes(p);
    filled.faces[p.faces.len()..].to_vec()
}

fn bridge(e: &Event) -> Reply {
    let label = "Bridge";
    let flow = Flow::new(label).number("Segments", 2.0);
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object with two openings"))
        } else {
            r
        };
    };
    // Two openings: the open borders, or the selected faces' two groups removed.
    let sel = selected_faces(&s.id, &p);
    let base = if sel.is_empty() {
        p.clone()
    } else {
        p.without_faces(&sel)
    };
    let make = |segs: usize| -> Result<Poly, String> {
        let loops = border_loops(&base);
        if loops.len() < 2 {
            return Err("the object needs two openings (or two selected face groups)".into());
        }
        let (a, b) = (&loops[0], &loops[1]);
        if a.len() != b.len() {
            return Err(format!(
                "the openings have {} and {} edges; they must match",
                a.len(),
                b.len()
            ));
        }
        let n = a.len();
        // Align: start b at its point nearest a[0]; b runs the other way round.
        let pa = |i: usize| base.verts[a[i % n] as usize];
        let mut bb: Vec<u32> = b.iter().rev().copied().collect();
        let k = (0..n)
            .min_by(|&x, &y| {
                dist(base.verts[bb[x] as usize], pa(0))
                    .total_cmp(&dist(base.verts[bb[y] as usize], pa(0)))
            })
            .unwrap();
        bb.rotate_left(k);
        let mut q = base.clone();
        let segs = segs.max(1);
        let mut rings: Vec<Vec<u32>> = vec![a.clone()];
        for t in 1..segs {
            let f = t as f64 / segs as f64;
            let start = q.verts.len() as u32;
            for i in 0..n {
                q.verts
                    .push(add(pa(i), scale(sub(base.verts[bb[i] as usize], pa(i)), f)));
            }
            rings.push((0..n as u32).map(|i| start + i).collect());
        }
        rings.push(bb);
        for w in rings.windows(2) {
            for i in 0..n {
                let j = (i + 1) % n;
                q.faces.push(vec![w[0][j], w[0][i], w[1][i], w[1][j]]);
            }
        }
        Ok(q)
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: make(c.n(0).unwrap_or(2.0).round() as usize)
                .map(|q| wire(&q))
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let q = make(c.n(0).unwrap().round() as usize)?;
            Ok(commit(
                &s.id,
                &p,
                &q,
                Carry::Position,
                None,
                label,
                format!("{} faces", q.faces.len()),
            ))
        },
    )
}

/// Where a picked corner lands: an existing cage point when the pick is near one (it is
/// shared, so the new face is welded on), else a new point.
pub fn append_corner(p: &Poly, at: Vec3, reach: f64) -> Option<u32> {
    (0..p.verts.len() as u32)
        .map(|v| (v, dist(p.verts[v as usize], at)))
        .filter(|(_, d)| *d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(v, _)| v)
}

/// How near a pick must be to a cage point to snap to it: a third of the shortest edge.
fn append_reach(p: &Poly) -> f64 {
    let ef = p.edge_faces();
    let shortest = ef
        .keys()
        .map(|e| dist(p.verts[e.0 as usize], p.verts[e.1 as usize]))
        .filter(|d| *d > 1e-9)
        .fold(f64::INFINITY, f64::min);
    if shortest.is_finite() { shortest / 3.0 } else { 0.0 }
}

/// T-Splines Append Face: four corners make one quad. Corners picked on (or near) points of
/// the selected cage reuse those points, so the face comes out welded; facing follows the
/// faces it joins. With no cage selected the face is a new TSClay object.
pub fn append_quad(p: &Poly, corners: &[Vec3], view_normal: Vec3) -> (Poly, usize) {
    let reach = append_reach(p);
    let mut q = p.clone();
    let mut face: Vec<u32> = Vec::with_capacity(corners.len());
    for &c in corners {
        let v = append_corner(p, c, reach).unwrap_or_else(|| {
            q.verts.push(c);
            (q.verts.len() - 1) as u32
        });
        if !face.contains(&v) {
            face.push(v);
        }
    }
    // A shared edge must run the other way round from the face that has it.
    let ef = p.edge_faces();
    let mut flip = None;
    for k in 0..face.len() {
        let (a, b) = (face[k], face[(k + 1) % face.len()]);
        if let Some(fs) = ef.get(&edge(a, b)) {
            let f = &p.faces[fs[0]];
            let same = (0..f.len()).any(|i| f[i] == a && f[(i + 1) % f.len()] == b);
            flip = Some(same);
            break;
        }
    }
    let flip = flip.unwrap_or_else(|| {
        // A free face faces the viewer.
        let n = (0..face.len()).fold([0.0; 3], |acc, k| {
            let (a, b) = (q.verts[face[k] as usize], q.verts[face[(k + 1) % face.len()] as usize]);
            add(acc, cross(a, b))
        });
        dot(n, view_normal) < 0.0
    });
    if flip {
        face.reverse();
    }
    q.faces.push(face);
    let f = q.faces.len() - 1;
    (q, f)
}

fn append_face(e: &Event) -> Reply {
    let label = "Append Face";
    let flow = Flow::new(label)
        .no_selection()
        .point("First corner (snaps to a cage point)")
        .point("Second corner")
        .point("Third corner")
        .point("Fourth corner");
    let existing = target(e);
    let empty = Poly { verts: Vec::new(), faces: Vec::new() };
    let base = existing.as_ref().map(|(_, p)| p).unwrap_or(&empty);
    let reach = append_reach(base);
    let corners = |c: &Collected, h: Option<Vec3>| -> Vec<Vec3> {
        let mut out: Vec<Vec3> = (0..4).filter_map(|i| c.p(i)).collect();
        if out.len() < 4 && let Some(h) = h {
            out.push(h);
        }
        out.into_iter()
            .map(|x| append_corner(base, x, reach).map_or(x, |v| base.verts[v as usize]))
            .collect()
    };
    let show = |c: &Collected, h: Option<Vec3>| -> Show {
        let pts = corners(c, h);
        let mut geo = Vec::new();
        for k in 0..pts.len() {
            let next = if k + 1 < pts.len() { Some(pts[k + 1]) } else if pts.len() == 4 { Some(pts[0]) } else { None };
            if let Some(n) = next {
                geo.push(Geo::Polyline { points: vec![pts[k], n], closed: false });
            }
        }
        Show { geo, ..Default::default() }
    };
    flow.step(e, &show, &|c| {
        let pts = corners(c, None);
        if pts.len() < 4 {
            return Err("pick four corners".into());
        }
        let (q, f) = append_quad(base, &pts, e.plane.normal());
        if q.faces[f].len() < 3 {
            return Err("the corners must be different points".into());
        }
        match &existing {
            Some((s, p)) => Ok(commit(&s.id, p, &q, Carry::Index(vec![]), None, label, "one face added (welded)".into())),
            None => Ok(Reply::finish(vec![out_geo(&q, 0, "TSClay face", &BTreeSet::new())])
                .say(format!("{label}: new TSClay face"))),
        }
    })
}

#[allow(dead_code)]
fn append_face_from_edge(e: &Event) -> Reply {
    let label = "Append Face";
    let flow = Flow::new(label)
        .point("Pick near an open edge")
        .point("Where the new face reaches");
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let make = |c: &Collected, to: Option<Vec3>| -> Option<Poly> {
        let a = c.p(0)?;
        let b = c.p(1).or(to)?;
        let naked = p.naked_edges();
        let n = e.plane.normal();
        let e0 = naked.iter().copied().min_by(|x, y| {
            let off = |ed: &Edge| {
                let m = scale(add(p.verts[ed.0 as usize], p.verts[ed.1 as usize]), 0.5);
                let c = sub(m, a);
                norm(sub(c, scale(n, dot(c, n))))
            };
            off(x).total_cmp(&off(y))
        })?;
        // The new quad: the edge (as its face runs it, reversed) and the edge moved to b.
        let ef = p.edge_faces();
        let f = ef[&e0][0];
        let face = &p.faces[f];
        let k = (0..face.len()).find(|&k| edge(face[k], face[(k + 1) % face.len()]) == e0)?;
        let (x, y) = (face[k], face[(k + 1) % face.len()]);
        let m = scale(add(p.verts[x as usize], p.verts[y as usize]), 0.5);
        let d = sub(b, m);
        let mut q = p.clone();
        q.verts.push(add(p.verts[y as usize], d));
        q.verts.push(add(p.verts[x as usize], d));
        let (ny, nx) = ((q.verts.len() - 2) as u32, (q.verts.len() - 1) as u32);
        q.faces.push(vec![y, x, nx, ny]);
        Some(q)
    };
    flow.step(
        e,
        &|c, h| Show {
            geo: make(c, h).map(|q| wire(&q)).unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            Ok(commit(
                &s.id,
                &p,
                &make(c, None).ok_or("pick an open edge")?,
                Carry::Index(vec![]),
                None,
                label,
                "one face added".into(),
            ))
        },
    )
}

fn project(e: &Event) -> Reply {
    whole(e, "Project to Plane", Carry::Index(vec![]), |p, sel| {
        let verts: BTreeSet<u32> = if sel.is_empty() {
            (0..p.verts.len() as u32).collect()
        } else {
            p.face_verts(sel)
        };
        let cen = scale(
            verts
                .iter()
                .fold([0.0; 3], |a, &v| add(a, p.verts[v as usize])),
            1.0 / verts.len() as f64,
        );
        let (o, n) = with_state(|s| s.plane).unwrap_or((cen, e.plane.normal()));
        let mut q = p.clone();
        for &v in &verts {
            let x = p.verts[v as usize];
            q.verts[v as usize] = sub(x, scale(n, dot(sub(x, o), n)));
        }
        Ok(q)
    })
}

fn match_curve(e: &Event) -> Reply {
    whole(e, "Match", Carry::Index(vec![]), |p, _| {
        let cv = curves(e)
            .into_iter()
            .next()
            .ok_or("select the SubD object and the curve to match")?;
        let path = Path::new(&cv.points, cv.closed).ok_or("curve")?;
        let loops = border_loops(p);
        let lp = loops
            .iter()
            .min_by(|a, b| {
                let d = |l: &Vec<u32>| {
                    l.iter()
                        .map(|&v| {
                            dist(
                                p.verts[v as usize],
                                path.at(path.closest(p.verts[v as usize])),
                            )
                        })
                        .sum::<f64>()
                        / l.len() as f64
                };
                d(a).total_cmp(&d(b))
            })
            .ok_or("the object has no open border")?;
        let mut q = p.clone();
        for &v in lp {
            let x = p.verts[v as usize];
            q.verts[v as usize] = path.at(path.closest(x));
        }
        Ok(q)
    })
}

fn weld(e: &Event) -> Reply {
    let tol = e.number("sd_tolerance", 0.01);
    let label = "Weld";
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select SubD objects"))
        } else {
            r
        };
    };
    // Other selected SubD objects join this one.
    let mut all = p.clone();
    let mut others = Vec::new();
    for o in e
        .selection
        .iter()
        .filter(|o| o.id != s.id && o.gem.is_none())
    {
        if let Some(q) = poly_of(o) {
            let base = all.verts.len() as u32;
            all.verts.extend(q.verts);
            all.faces.extend(
                q.faces
                    .into_iter()
                    .map(|f| f.into_iter().map(|i| i + base).collect()),
            );
            others.push(o.id.clone());
        }
    }
    let q = all.welded(tol);
    if !matches!(e.input, Input::Enter) {
        return Reply::ask(
            format!(
                "{label}: {} → {} vertices. Enter to weld",
                all.verts.len(),
                q.verts.len()
            ),
            json!({}),
        )
        .want(Want::Objects)
        .preview(wire(&q));
    }
    let mut r = commit(
        &s.id,
        &p,
        &q,
        Carry::Position,
        None,
        label,
        format!("{} vertices welded", all.verts.len() - q.verts.len()),
    );
    r.delete = others;
    r
}

fn symmetry(e: &Event) -> Reply {
    let axis = e.text("sd_symmetry", "x").to_owned();
    let (o, n) = with_state(|s| s.plane)
        .map(|(o, _)| (o, if axis == "y" { e.plane.y } else { e.plane.x }))
        .unwrap_or((
            e.plane.origin,
            if axis == "y" { e.plane.y } else { e.plane.x },
        ));
    whole(e, "Symmetry", Carry::Mirror(o, unit(n)), |p, _| {
        let side = |v: Vec3| dot(sub(v, o), n);
        // Keep the positive half (faces with their center on it), snap the seam, mirror.
        let drop: BTreeSet<usize> = (0..p.faces.len())
            .filter(|&f| side(p.face_center(f)) < 0.0)
            .collect();
        let mut half = p.without_faces(&drop);
        for v in &mut half.verts {
            let d = side(*v);
            if d.abs() < 1e-6 || d < 0.0 {
                *v = sub(*v, scale(n, d));
            }
        }
        let mut m = half.flipped();
        for v in &mut m.verts {
            *v = sub(*v, scale(n, 2.0 * side(*v)));
        }
        let base = half.verts.len() as u32;
        let mut out = half.clone();
        out.verts.extend(m.verts);
        out.faces.extend(
            m.faces
                .into_iter()
                .map(|f| f.into_iter().map(|i| i + base).collect()),
        );
        Ok(out.welded(1e-6))
    })
}

fn wrap(e: &Event) -> Reply {
    whole(e, "Wrap", Carry::Index(vec![]), |p, sel| {
        let me = target(e).map(|t| t.0.id.clone()).unwrap_or_default();
        let other = e
            .selection
            .iter()
            .find(|s| s.id != me && s.mesh.is_some())
            .ok_or("select the SubD object, then the object to wrap onto")?;
        let m = other.mesh.as_ref().unwrap();
        let verts: BTreeSet<u32> = if sel.is_empty() {
            (0..p.verts.len() as u32).collect()
        } else {
            p.face_verts(sel)
        };
        let mut q = p.clone();
        for &v in &verts {
            if let Some(c) = lamynus_addon_geom::section::closest_on_mesh(m, p.verts[v as usize]) {
                q.verts[v as usize] = c;
            }
        }
        Ok(q)
    })
}

fn shell(e: &Event) -> Reply {
    let label = "Shell";
    let flow = Flow::new(label).number("Thickness", 0.5);
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    flow.step(
        e,
        &|c, _| Show {
            geo: c
                .n(0)
                .map(|t| wire(&subd::shell(&p, t)))
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            Ok(commit(
                &s.id,
                &p,
                &subd::shell(&p, c.n(0).unwrap()),
                Carry::Index((0..p.verts.len() as u32).map(|v| (v, v + p.verts.len() as u32)).collect()),
                None,
                label,
                format!("{} mm", fmt(c.n(0).unwrap())),
            ))
        },
    )
}

fn level(e: &Event) -> Reply {
    let label = "Subdivision Level";
    let flow = Flow::new(label).number("Levels", 2.0);
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    let sh = sharpness(&s.id, &p);
    let keep_cage = e.flag("sd_keep_cage", false);
    flow.step(
        e,
        &|c, _| Show {
            geo: c
                .n(0)
                .map(|n| wire(&sharpen::subdivide(&p, n.round().clamp(0.0, 4.0) as usize, &sh)))
                .unwrap_or_default(),
            ..Default::default()
        },
        &|c| {
            let n = c.n(0).unwrap().round().clamp(0.0, 4.0) as usize;
            let (smooth, left) = sharpen::refine(&p, n, &sh);
            if keep_cage {
                return Ok(Reply::finish(vec![out_geo(
                    &smooth,
                    0,
                    "SubD smooth",
                    &BTreeSet::new(),
                )])
                .say(format!(
                    "{label}: {} faces, the cage kept",
                    smooth.faces.len()
                )));
            }
            Ok(commit_sharp(
                &s.id,
                &smooth,
                &left,
                None,
                label,
                format!(
                    "{} faces ({} creased edges kept sharp)",
                    smooth.faces.len(),
                    sh.edges.len()
                ),
            ))
        },
    )
}

// ---- selection -------------------------------------------------------------------------------

#[derive(Default, Serialize, Deserialize)]
struct Picks {
    faces: BTreeSet<usize>,
}

/// Loop, Ring, UV, Paint and Coplanar: pick faces / edges, they join the selection; Enter
/// keeps it.
fn pick_select(e: &Event) -> Reply {
    let cmd = e.command.as_str();
    let label = match cmd {
        SELECT_RING => "Select Ring",
        SELECT_LOOP => "Select Loop",
        SELECT_UV => "Select UV",
        SELECT_COPLANAR => "Select Coplanar",
        _ => "Paint Selection",
    };
    let Some((s, p)) = target(e) else {
        return ask_target(label);
    };
    if host_cages() && cmd != PAINT && !host_picks(&s.id).is_empty() {
        return host_select(e, label, &s.id, &p);
    }
    let mut st: Picks = load(e);
    if matches!(e.input, Input::Start) {
        st.faces = selected_faces(&s.id, &p);
    }
    let dir = e.plane.normal();
    let uv_v = e.text("sd_uv", "u") == "v";
    let angle = e.number("sd_coplanar_angle", 5.0).to_radians().cos();
    let picked = |q: Vec3| -> BTreeSet<usize> {
        match cmd {
            SELECT_RING => p
                .pick_edge(q, dir)
                .map(|ed| p.face_ring(ed).into_iter().collect())
                .unwrap_or_default(),
            SELECT_LOOP => p
                .pick_edge(q, dir)
                .map(|ed| p.face_loop(ed).into_iter().collect())
                .unwrap_or_default(),
            SELECT_UV => p
                .pick_face(q, dir)
                .map(|f| {
                    let face = &p.faces[f];
                    let k = if uv_v { 1 } else { 0 };
                    p.face_ring(edge(face[k % face.len()], face[(k + 1) % face.len()]))
                        .into_iter()
                        .collect()
                })
                .unwrap_or_default(),
            SELECT_COPLANAR => p
                .pick_face(q, dir)
                .map(|f0| {
                    let n0 = p.face_normal(f0);
                    let ef = p.edge_faces();
                    let mut set = BTreeSet::from([f0]);
                    let mut stack = vec![f0];
                    while let Some(f) = stack.pop() {
                        let face = &p.faces[f];
                        for k in 0..face.len() {
                            for &g in &ef[&edge(face[k], face[(k + 1) % face.len()])] {
                                if !set.contains(&g) && dot(p.face_normal(g), n0) >= angle {
                                    set.insert(g);
                                    stack.push(g);
                                }
                            }
                        }
                    }
                    set
                })
                .unwrap_or_default(),
            _ => p.pick_face(q, dir).into_iter().collect(),
        }
    };
    match &e.input {
        Input::Point { point } => {
            let add_faces = picked(*point);
            // Paint toggles; the others add.
            for f in add_faces {
                if cmd == PAINT && st.faces.contains(&f) {
                    st.faces.remove(&f);
                } else {
                    st.faces.insert(f);
                }
            }
            set_selected(&s.id, &p, st.faces.clone());
        }
        Input::Enter => {
            set_selected(&s.id, &p, st.faces.clone());
            return Reply::finish(Vec::new())
                .say(format!("{label}: {} faces selected", st.faces.len()));
        }
        _ => {}
    }
    let mut preview = highlight(&p, &st.faces);
    if let Input::Hover { point } = &e.input {
        preview.extend(highlight(&p, &picked(*point)));
    }
    Reply::ask(
        format!(
            "{label}: click on the object ({} faces selected), Enter to keep",
            st.faces.len()
        ),
        save(&st),
    )
    .want(Want::Point)
    .preview(preview)
}

fn quick_select(e: &Event) -> Reply {
    let cmd = e.command.as_str();
    let label = match cmd {
        SELECT_ALL => "Select All",
        SELECT_NONE => "Select None",
        GROW => "Grow Selection",
        SHRINK => "Shrink Selection",
        INVERT => "Invert Selection",
        SELECT_CREASED => "Select Creased",
        _ => "Select Naked",
    };
    let Some((s, p)) = target(e) else {
        let r = ask_target(label);
        return if matches!(e.input, Input::Enter) {
            r.refuse(format!("{label}: select a SubD object"))
        } else {
            r
        };
    };
    if host_cages() {
        return host_select(e, label, &s.id, &p);
    }
    let cur = selected_faces(&s.id, &p);
    let ef = p.edge_faces();
    let neighbours = |f: usize| -> Vec<usize> {
        let face = &p.faces[f];
        (0..face.len())
            .flat_map(|k| ef[&edge(face[k], face[(k + 1) % face.len()])].clone())
            .filter(|&g| g != f)
            .collect()
    };
    let all: BTreeSet<usize> = (0..p.faces.len()).collect();
    let next: BTreeSet<usize> = match cmd {
        SELECT_ALL => all,
        SELECT_NONE => BTreeSet::new(),
        GROW => cur
            .iter()
            .flat_map(|&f| neighbours(f))
            .chain(cur.iter().copied())
            .collect(),
        SHRINK => cur
            .iter()
            .copied()
            .filter(|&f| {
                neighbours(f).iter().all(|g| cur.contains(g))
                    && neighbours(f).len() >= p.faces[f].len()
            })
            .collect(),
        INVERT => all.difference(&cur).copied().collect(),
        SELECT_CREASED => {
            let cr = creases(&s.id, &p);
            cr.iter()
                .flat_map(|ed| ef.get(ed).cloned().unwrap_or_default())
                .chain(cur.iter().copied())
                .collect()
        }
        _ => ef
            .iter()
            .filter(|(_, f)| f.len() == 1)
            .flat_map(|(_, f)| f.clone())
            .chain(cur.iter().copied())
            .collect(),
    };
    if !matches!(e.input, Input::Enter) {
        return Reply::ask(format!("{label}: {} faces. Enter", next.len()), json!({}))
            .want(Want::Objects)
            .preview(highlight(&p, &next));
    }
    let n = next.len();
    set_selected(&s.id, &p, next);
    Reply::finish(Vec::new()).say(format!("{label}: {n} faces selected"))
}

fn selection_sets(e: &Event) -> Reply {
    let flow = Flow::new("Selection Sets").choice("Action", &["Save", "Load"], "Save");
    let name = e.text("sd_set_name", "1").to_owned();
    let Some((s, p)) = target(e) else {
        return ask_target("Selection Sets");
    };
    flow.step(e, &|_, _| Show::default(), &|c| {
        let key = format!("{}#{name}", s.id);
        if c.opt(&flow, "Action") == "Load" {
            let set = with_state(|st| st.sets.get(&key).cloned())
                .ok_or(format!("no set {name} for this object"))?;
            let faces: BTreeSet<usize> = set.into_iter().filter(|&f| f < p.faces.len()).collect();
            let n = faces.len();
            set_selected(&s.id, &p, faces);
            Ok(Reply::finish(Vec::new())
                .say(format!("Selection Sets: set {name} loaded ({n} faces)")))
        } else {
            let faces = selected_faces(&s.id, &p);
            let n = faces.len();
            with_state(|st| {
                st.sets.insert(key, faces.into_iter().collect());
            });
            Ok(Reply::finish(Vec::new()).say(format!("Selection Sets: {n} faces saved as {name}")))
        }
    })
}

fn set_plane(e: &Event) -> Reply {
    let flow = Flow::new("Set SubD Plane").point("Pick the face the plane lies on");
    let Some((_, p)) = target(e) else {
        return ask_target("Set SubD Plane");
    };
    flow.step(e, &|_, _| Show::default(), &|c| {
        let f = p
            .pick_face(c.p(0).unwrap(), e.plane.normal())
            .ok_or("pick a face")?;
        let (o, n) = (p.face_center(f), p.face_normal(f));
        with_state(|s| s.plane = Some((o, n)));
        let fr = Frame::new(o, n, sub(p.verts[p.faces[f][0] as usize], o));
        let sq: Vec<Vec3> = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .iter()
            .map(|q| fr.point([q[0] * 3.0, q[1] * 3.0, 0.0]))
            .collect();
        let mut r =
            Reply::finish(Vec::new()).say("Set SubD Plane: Project to Plane and Symmetry use it");
        r.preview = vec![Geo::Polyline {
            points: sq,
            closed: true,
        }];
        Ok(r)
    })
}

fn reset_plane(e: &Event) -> Reply {
    let flow = Flow::new("Reset SubD Plane").no_selection();
    flow.step(e, &|_, _| Show::default(), &|_| {
        with_state(|s| s.plane = None);
        Ok(Reply::finish(Vec::new()).say("Reset SubD Plane: back to the CPlane"))
    })
}

fn isocurves(e: &Event) -> Reply {
    let smooth = e.flag("sd_iso_smooth", true);
    let label = "Create Isocurves";
    let flow = Flow::new(label).point("Pick an edge of the loop");
    let Some((s, p)) = target(e) else {
        return ask_target(label);
    };
    let make = |q: Vec3| -> Option<Geo> {
        let ed = p.pick_edge(q, e.plane.normal())?;
        let lp = p.edge_loop(ed);
        // Order the loop's edges into a vertex chain.
        let segs: Vec<[Vec3; 2]> = lp
            .iter()
            .map(|ed| [p.verts[ed.0 as usize], p.verts[ed.1 as usize]])
            .collect();
        let (pts, closed) = lamynus_addon_geom::section::chain(&segs, 1e-9)
            .into_iter()
            .next()?;
        if smooth {
            interpolate(&pts, 3, closed)
        } else {
            Some(Geo::Polyline {
                points: pts,
                closed,
            })
        }
    };
    let _ = &s;
    flow.step(
        e,
        &|_, h| Show {
            geo: h.and_then(make).into_iter().collect(),
            ..Default::default()
        },
        &|c| {
            Ok(
                Reply::finish(vec![make(c.p(0).unwrap()).ok_or("pick an edge")?])
                    .say(format!("{label}: curve along the edge loop")),
            )
        },
    )
}

/// For tests: the cage of a reply's replaced object.
pub fn cage_of(g: &Geo) -> Poly {
    match g {
        Geo::Mesh {
            vertices,
            triangles,
            ..
        } => Poly::from_mesh(&Mesh {
            vertices: vertices.clone(),
            triangles: triangles.clone(),
        }),
        Geo::Cage { vertices, faces, .. } => Poly { verts: vertices.clone(), faces: faces.clone() },
        _ => Poly::default(),
    }
}

mod tsclay;
pub mod clay_rings;
pub mod clay_primitives;
use tsclay::{
    crease, edit_points, extrude_curve, hub, flatten, insert_point, make_uniform, merge, remove_creases, slide,
    smooth_toggle, thicken, unweld, weight,
};

#[cfg(test)]
mod tests;

/// A selection command on an Lamynus that keeps cages: it reads Lamynus's own T-Spline selection
/// (points, edges or faces) and leaves the result selected there, where Lamynus's manipulator drags
/// it. It runs at once: nothing to click.
fn host_select(e: &Event, label: &str, id: &str, p: &Poly) -> Reply {
    use lamynus_addon_geom::subd::selection::{self as sel, Component, Operation};
    let cmd = e.command.as_str();
    let cur = host_picks(id);
    let comps: BTreeSet<Component> = cur
        .faces
        .iter()
        .map(|f| Component::Face(*f))
        .chain(cur.edges.iter().map(|x| Component::Edge(*x)))
        .chain(cur.verts.iter().map(|v| Component::Vertex(*v)))
        .collect();
    let ef = p.edge_faces();
    // The kind the user works in: what is selected, else faces.
    let kind = if !cur.edges.is_empty() {
        1
    } else if !cur.verts.is_empty() {
        2
    } else {
        0
    };
    let all = |k: usize| -> HostPicks {
        match k {
            1 => HostPicks { edges: ef.keys().copied().collect(), ..Default::default() },
            2 => HostPicks { verts: (0..p.verts.len() as u32).collect(), ..Default::default() },
            _ => HostPicks { faces: (0..p.faces.len()).collect(), ..Default::default() },
        }
    };
    let from = |set: BTreeSet<Component>| -> HostPicks {
        let mut h = HostPicks::default();
        for c in set {
            match c {
                Component::Face(f) => {
                    h.faces.insert(f);
                }
                Component::Edge(x) => {
                    h.edges.insert(x);
                }
                Component::Vertex(v) => {
                    h.verts.insert(v);
                }
            }
        }
        h
    };
    let op = |o: Operation| sel::select(&p.faces, &comps, o).map(from);
    let next: Result<HostPicks, String> = match cmd {
        SELECT_ALL => Ok(all(kind)),
        SELECT_NONE => Ok(HostPicks::default()),
        INVERT => {
            let a = all(kind);
            Ok(HostPicks {
                faces: a.faces.difference(&cur.faces).copied().collect(),
                edges: a.edges.difference(&cur.edges).copied().collect(),
                verts: a.verts.difference(&cur.verts).copied().collect(),
            })
        }
        GROW => op(Operation::Grow).map_err(str::to_owned),
        SHRINK => op(Operation::Shrink).map_err(str::to_owned),
        SELECT_LOOP => op(Operation::Loop).map_err(str::to_owned),
        SELECT_RING => op(Operation::Ring).map_err(str::to_owned),
        SELECT_CREASED => Ok(HostPicks {
            edges: creases(id, p).into_iter().chain(cur.edges.iter().copied()).collect(),
            ..Default::default()
        }),
        SELECT_NAKED => Ok(HostPicks {
            edges: ef.iter().filter(|(_, f)| f.len() == 1).map(|(x, _)| *x).chain(cur.edges.iter().copied()).collect(),
            ..Default::default()
        }),
        SELECT_UV => {
            let k = if e.text("sd_uv", "u") == "v" { 1 } else { 0 };
            let mut faces = cur.faces.clone();
            for &f in &cur.faces {
                let face = &p.faces[f];
                faces.extend(p.face_ring(edge(face[k % face.len()], face[(k + 1) % face.len()])));
            }
            if cur.faces.is_empty() { Err("Select T-Spline faces".into()) } else { Ok(HostPicks { faces, ..Default::default() }) }
        }
        SELECT_COPLANAR => {
            let angle = e.number("sd_coplanar_angle", 5.0).to_radians().cos();
            let mut set = cur.faces.clone();
            let mut stack: Vec<usize> = set.iter().copied().collect();
            while let Some(f) = stack.pop() {
                let n0 = p.face_normal(f);
                let face = &p.faces[f];
                for k in 0..face.len() {
                    for &g in &ef[&edge(face[k], face[(k + 1) % face.len()])] {
                        if !set.contains(&g) && dot(p.face_normal(g), n0) >= angle {
                            set.insert(g);
                            stack.push(g);
                        }
                    }
                }
            }
            if cur.faces.is_empty() { Err("Select T-Spline faces".into()) } else { Ok(HostPicks { faces: set, ..Default::default() }) }
        }
        _ => Err("unknown selection".into()),
    };
    match next {
        Ok(h) => {
            let n = h.faces.len() + h.edges.len() + h.verts.len();
            let what = if !h.edges.is_empty() { "edges" } else if !h.verts.is_empty() { "points" } else { "faces" };
            show_picks(id, &h);
            Reply::finish(Vec::new()).say(format!("{label}: {n} {what} selected"))
        }
        Err(why) => Reply::ask(format!("{label}: {why}"), json!({})).refuse(format!("{label}: {why}")),
    }
}
