// SPDX-License-Identifier: LGPL-2.1-or-later
//! Interactive add-on commands (`interactive = true`): Polyline, Circle, Move, Gem Cutter …
//!
//! The controller owns one session at a time. Every input becomes one JSON step to the add-on
//! (see `lamynus_addon_abi::session`): a click or typed coordinate is a `point`, the cursor moving
//! is a `hover` (preview only, the state does not advance), a clicked or typed command-line
//! option is an `option`, Enter is `enter`. The add-on answers with the prompt, the options
//! ("sub-commands") shown above the command line, a preview drawn over the viewports, and
//! finally the geometry to create or the transform to apply to the selection — committed here
//! in one transaction, so one Undo removes everything the command did.
//!
//! Add-ons work in world millimetres; this module converts to and from document units.
use super::Controller;
use lamynus_addon_abi::session::{self as s, Event, Geo, Input, Reply, Selected, SubPick, Want};
use lamynus_core::{
    Error, Result,
    geometry::{Curve, Geometry, Mesh, NurbsCurve, Point3, Transform},
    model::{Entity, Extension, GEM_EXTENSION_SLOT, SETTING_STYLES_SLOT},
    transaction::{Mutation, TransactionRequest},
};
use serde_json::Value;

/// Samples drawn per previewed curve.
pub(super) const PREVIEW_SAMPLES: usize = 129;
/// Most selected objects described to an add-on per step.
const MAX_SELECTION: usize = 20_000;
/// Most triangles sent with the selection to a `mesh_data` command per step.
const MAX_SELECTION_TRIANGLES: usize = 2_000_000;

pub(super) type BooleanDefinitions = std::collections::BTreeMap<lamynus_core::identity::DefinitionId, u64>;

/// Resolve a direct mesh or a chain of single-member mesh instances in document space.
pub(super) fn boolean_mesh_source<'a>(document: &'a lamynus_core::model::Document, root: &'a Entity, max_depth: usize)
    -> Result<Option<(&'a Mesh, Transform, BooleanDefinitions)>> {
    let mut entity = root;
    let mut placement = Transform::identity();
    let mut definitions = BooleanDefinitions::new();
    loop {
        placement = placement.compose(entity.placement)?;
        match &entity.geometry {
            Geometry::Mesh(mesh) => return Ok(Some((mesh, placement, definitions))),
            Geometry::Instance(id) => {
                if definitions.len() >= max_depth { return Err(Error::Budget("Boolean instance depth")); }
                let definition = document.definitions.get(id).ok_or(Error::Missing("Boolean instance definition"))?;
                if definitions.insert(*id, definition.revision).is_some() { return Err(Error::Invalid("Boolean instance cycle")); }
                if definition.members.len() != 1 { return Err(Error::Unsupported("Boolean instance requires one mesh member")); }
                entity = &definition.members[0];
            }
            _ if definitions.is_empty() => return Ok(None),
            _ => return Err(Error::Unsupported("Boolean instance requires a mesh member")),
        }
    }
}

/// Build Boolean mesh input from document geometry, never from display buffers.
/// Planar polygon faces use bounded source triangulation; invalid faces refuse.
pub(super) fn boolean_source_mesh(mesh: &Mesh, placement: &Transform, k: f64, tolerance_mm: f64, cancel: Option<&lamynus_core::transaction::Cancellation>) -> Result<s::SelectedMesh> {
    let check_cancel = || if cancel.is_some_and(lamynus_core::transaction::Cancellation::is_canceled) { Err(Error::Canceled) } else { Ok(()) };
    check_cancel()?;
    let count = mesh.faces.iter().enumerate().try_fold(0usize, |sum, (index, face)| {
        if index & 255 == 0 { check_cancel()?; }
        if face.len() < 3 { return Err(Error::Invalid("Boolean mesh face")); }
        sum.checked_add(face.len().checked_sub(2).ok_or(Error::Invalid("Boolean mesh face"))?)
            .ok_or(Error::Overflow("Boolean mesh triangles"))
    })?;
    if count > 25_000 { return Err(Error::Budget("Boolean mesh triangles")); }
    let mut vertices = Vec::new();
    vertices.try_reserve_exact(mesh.vertices.len()).map_err(|_| Error::Budget("Boolean mesh vertices"))?;
    for (index, point) in mesh.vertices.iter().enumerate() {
        if index & 255 == 0 { check_cancel()?; }
        let world = mm(placement.point(*point)?, k);
        if world.iter().any(|coordinate| !coordinate.is_finite()) { return Err(Error::Invalid("Boolean mesh world vertex")); }
        vertices.push(world);
    }
    let mut triangles = Vec::new();
    triangles.try_reserve_exact(count).map_err(|_| Error::Budget("Boolean mesh triangles"))?;
    let mut triangulation_work = 0;
    for face in &mesh.faces {
        check_cancel()?;
        if face.len() > 3 {
            let result = if let Some(cancel) = cancel {
                lamynus_core::mesh_triangulation::triangulate_face_cancellable(&vertices, face, tolerance_mm, &mut triangulation_work, 2_000_000, cancel)
            } else {
                lamynus_core::mesh_triangulation::triangulate_face(&vertices, face, tolerance_mm, &mut triangulation_work, 2_000_000)
            }?;
            triangles.extend(result);
            continue;
        }
        let point = |index: u32| vertices.get(index as usize).copied().ok_or(Error::Invalid("Boolean mesh face index"));
        let a = point(face[0])?;
        let normal = s::cross(s::sub(point(face[1])?, a), s::sub(point(face[2])?, a));
        let normal_len = s::norm(normal);
        if !normal_len.is_finite() || normal_len == 0.0 { return Err(Error::Invalid("Boolean mesh degenerate face")); }
        for i in 1..face.len() - 1 { triangles.push([face[0], face[i], face[i + 1]]); }
    }
    Ok(s::SelectedMesh { vertices, triangles })
}

fn weld_selected_mesh(mesh: &s::SelectedMesh, tol: f64) -> s::SelectedMesh {
    let inv = 1.0 / tol.max(1e-9);
    let mut map = std::collections::HashMap::<[i64; 3], u32>::new();
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    let remap: Vec<u32> = mesh
        .vertices
        .iter()
        .map(|&p| {
            let key = [
                (p[0] * inv).round() as i64,
                (p[1] * inv).round() as i64,
                (p[2] * inv).round() as i64,
            ];
            *map.entry(key).or_insert_with(|| {
                vertices.push(p);
                (vertices.len() - 1) as u32
            })
        })
        .collect();
    let mut triangles = Vec::with_capacity(mesh.triangles.len());
    for t in &mesh.triangles {
        let tri = [
            remap[t[0] as usize],
            remap[t[1] as usize],
            remap[t[2] as usize],
        ];
        if tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2] {
            triangles.push(tri);
        }
    }
    s::SelectedMesh {
        vertices,
        triangles,
    }
}

#[derive(Debug, Clone)]
pub struct AddonSession {
    pub(super) profile_edit: Option<super::profile_msr::Edit>,
    reverse_boolean: bool,
    extract_edges: Option<std::sync::Arc<super::tspline_edges::ExtractEdges>>,
    prompt_session: uuid::Uuid,
    prompt_revision: u64,
    pub code: String,
    pub label: String,
    pub(super) drawing_modifiers: (bool, bool),
    pub(crate) surface_grip: Option<(usize, bool)>,
    pub typed: Option<String>,
    pub owner: String,
    /// The last reply that advanced the command (prompt, options, want, preview).
    pub reply: Reply,
    /// Preview lines (document units) of the last reply, the hover preview and the
    /// selection under `preview_transforms`.
    pub lines: Vec<[Point3; 2]>,
    pub hover_lines: Vec<[Point3; 2]>,
    pub(crate) curve_hover_handles: Option<Value>,
    /// Shaded preview triangles (document units) of the last reply.
    pub tris: Vec<[Point3; 3]>,
    /// Rubber band start (document units) from the last hover or reply.
    pub rubber_from: Option<Point3>,
    /// The last accepted point (document units), for `@dx,dy` input.
    pub last_point: Option<Point3>,
    selection_seen: u64,
    /// The subobject picks seen last (a second edge of the same object is a new selection).
    sub_seen: u64,
    /// The pointer position last sent as a hover event; the UI reports it every frame.
    pub(super) hover_at: Option<Point3>,
    /// The command reads the triangles of selected meshes (`mesh_data = true`).
    mesh_data: bool,
    /// The command reads trimmed surfaces exactly (`brep_data = true`).
    brep_data: bool,
    /// Every object selected at some step: a command that asks for two groups (Boolean
    /// Difference: first the objects, then the cutters) may change all of them.
    pub(super) seen: std::collections::BTreeSet<lamynus_core::identity::ObjectId>,
    /// Boolean Builder's accepted first group is retained by its add-on state.
    pub(super) boolean_sources: std::collections::BTreeMap<lamynus_core::identity::ObjectId, lamynus_core::identity::SourceStamp>,
    /// Selected inputs used for the last Boolean preview, including the current cutters.
    pub(super) boolean_preview_sources: std::collections::BTreeMap<lamynus_core::identity::ObjectId, lamynus_core::identity::SourceStamp>,
    pub(super) boolean_definitions: BooleanDefinitions,
    pub(super) boolean_preview_definitions: BooleanDefinitions,
    pub(super) boolean_source_tolerance: Option<f64>,
    boolean_preview_tolerance: Option<f64>,
    /// Where the last selecting click landed (document units): Fillet, Extend, Match … read
    /// which part of a curve was picked.
    pick: Option<Point3>,
}

impl AddonSession {
    pub(super) fn reset_boolean_inputs(&mut self) {
        self.boolean_sources.clear();
        self.boolean_definitions.clear();
        self.boolean_source_tolerance = None;
        self.boolean_preview_sources.clear();
        self.boolean_preview_definitions.clear();
        self.boolean_preview_tolerance = None;
        self.seen.clear();
        self.lines.clear();
        self.pick = None;
        self.reply.state = Value::Null;
    }

    fn uses_setting_gems(&self) -> bool {
        matches!(self.owner.as_str(), "lamynus_matrix" | "lamynus_settings" | "lamynus_setting_tools" | "lamynus_cutters" | "gem_cutter")
            && (crate::menu_catalog::SETTING.contains(&self.code.as_str())
                || matches!(self.code.as_str(), "BuilderGemCutter" | "BuilderGemCutterLibrary" | "TSClayBezel"))
    }

    /// Identity of the current advancing input state, excluding ordinary hover previews.
    pub fn prompt_token(&self) -> (uuid::Uuid, u64) {
        (self.prompt_session, self.prompt_revision)
    }
    /// `Close=No`, `Length`, `Undo` … as shown above the command line, in the interface
    /// language (`Khép kín=Không` in Vietnamese). The first item stays the option's name.
    pub fn tokens(&self, tr: &lamynus_addons::i18n::Tr) -> Vec<(String, String)> {
        self.reply
            .options
            .iter()
            .map(|o| (o.name.clone(), tr.token(&o.name, o.value.as_deref())))
            .collect()
    }
    pub fn wants(&self) -> Want {
        self.reply.want
    }
}

// The outer polygon defines the exact parameter bounds, even for a curved
// face. Keep the same 1% margin as ShrinkTrimmedSrf and clip at the domain.
fn shrink_window(trim: &lamynus_core::rhino_semantics::TrimmedSurface) -> [[f64; 2]; 2] {
    std::array::from_fn(|i| {
        let [a, b] = trim.underlying.domain[i];
        let mut lo = 1.0_f64;
        let mut hi = 0.0_f64;
        for p in &trim.outer {
            let t = (p[i] - a) / (b - a);
            lo = lo.min(t);
            hi = hi.max(t);
        }
        [(lo - 0.01).max(0.0), (hi + 0.01).min(1.0)]
    })
}

fn shrink_trim_record(entity: &Entity, geometry: &Geometry) -> Result<Extension> {
    let limits = lamynus_core::budget::Limits::default();
    let mut trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits)?
        .ok_or(Error::Missing("original trim loops"))?;
    let Geometry::Surface(surface) = geometry else {
        return Err(Error::Invalid("shrunken surface"));
    };
    let window = shrink_window(&trim);
    for uv in trim.outer.iter_mut().chain(trim.inners.iter_mut().flatten()) {
        for i in 0..2 {
            let [a, b] = trim.underlying.domain[i];
            let [start, end] = surface.domain[i];
            let [lo, hi] = window[i];
            let t = ((uv[i] - a) / (b - a) - lo) / (hi - lo);
            uv[i] = start + t * (end - start);
        }
    }
    trim.underlying = surface.clone();
    trim.validate(&limits)?;
    trim.to_extension()
}

fn mm(p: Point3, k: f64) -> s::Vec3 {
    [p[0] * k, p[1] * k, p[2] * k]
}
fn doc(p: s::Vec3, k: f64) -> Point3 {
    [p[0] / k, p[1] / k, p[2] / k]
}

/// A row-major add-on matrix (millimetres) as a document transform.
fn to_transform(m: &[f64; 16], k: f64) -> Result<Transform> {
    let mut t = Transform::identity();
    for i in 0..3 {
        for j in 0..3 {
            t.0[i][j] = m[i * 4 + j];
        }
        t.0[i][3] = m[i * 4 + 3] / k;
    }
    if m[12..16] != [0.0, 0.0, 0.0, 1.0] {
        return Err(Error::Invalid("add-on transform"));
    }
    t.validate()?;
    Ok(t)
}

/// The layer a geometry asks for, by name.
fn layer_of(g: &Geo) -> Option<&str> {
    match g {
        Geo::Mesh { layer, .. } | Geo::Cage { layer, .. } => layer.as_deref(),
        _ => None,
    }
}

/// The `lamynus.tspline.box_cage` record an add-on cage is stored with: Lamynus's own T-Spline cage
/// marker, plus the add-on's crease data and whether the cage is shown smooth.
pub(crate) fn cage_extension(g: &Geo) -> Option<Extension> {
    let Geo::Cage { sharpness, smooth, .. } = g else { return None };
    let mut payload = serde_json::json!({ "representation": "polygon_cage", "smooth": smooth });
    if let Some(s) = sharpness {
        payload["sharpness"] = s.clone();
    }
    Extension::new(1, payload.to_string()).ok()
}

/// A T-Spline cage object as the add-on sees it (world mm), with the add-on's crease data.
fn cage_in_world(entity: &Entity, k: f64) -> Option<Geo> {
    if !lamynus_core::model::is_tspline_box_cage(entity) {
        return None;
    }
    let Geometry::Mesh(mesh) = &entity.geometry else { return None };
    let payload = entity
        .extension(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT)
        .and_then(|x| serde_json::from_str::<Value>(&x.payload).ok())
        .unwrap_or_default();
    Some(Geo::Cage {
        name: entity.label.clone(),
        vertices: mesh
            .vertices
            .iter()
            .map(|q| entity.placement.point(*q).map(|w| mm(w, k)))
            .collect::<Result<_>>()
            .ok()?,
        faces: mesh.faces.clone(),
        sharpness: payload.get("sharpness").cloned(),
        smooth: payload.get("smooth").and_then(Value::as_bool).unwrap_or(false),
        layer: None,
    })
}

/// One add-on geometry in document units.
pub(super) fn to_geometry(g: &Geo, k: f64) -> Result<(Geometry, Option<Value>, String)> {
    let finite = |p: &s::Vec3| p.iter().all(|v| v.is_finite());
    let name = |n: &str| n.to_owned();
    Ok(match g {
        Geo::Point { point } => {
            if !finite(point) {
                return Err(Error::Invalid("add-on point"));
            }
            (Geometry::Point(doc(*point, k)), None, name("Point"))
        }
        Geo::Line { start, end } => (
            Geometry::Curve(Curve::Line {
                start: doc(*start, k),
                end: doc(*end, k),
                domain: [0.0, s::dist(*start, *end) / k],
            }),
            None,
            name("Line"),
        ),
        Geo::Polyline { points, closed } => {
            let mut poles: Vec<Point3> = points.iter().map(|p| doc(*p, k)).collect();
            if *closed && poles.len() > 2 && poles.first() != poles.last() {
                poles.push(poles[0]);
            }
            if poles.len() < 2 {
                return Err(Error::Invalid("polyline needs two points"));
            }
            if poles.len() == 2 {
                return to_geometry(
                    &Geo::Line {
                        start: points[0],
                        end: points[1],
                    },
                    k,
                );
            }
            let n = poles.len();
            let mut knots = vec![0.0; 2];
            knots.extend((1..n - 1).map(|i| i as f64));
            knots.extend([(n - 1) as f64; 2]);
            (
                Geometry::Curve(Curve::Nurbs(NurbsCurve {
                    degree: 1,
                    weights: vec![1.0; n],
                    poles,
                    knots,
                    domain: [0.0, (n - 1) as f64],
                    periodic: false,
                    reversed: false,
                    seam: None,
                })),
                None,
                name("Polyline"),
            )
        }
        Geo::Circle {
            center,
            x,
            y,
            radius,
        } => (
            Geometry::Curve(Curve::Circle {
                center: doc(*center, k),
                x: s::unit(*x),
                y: s::unit(*y),
                radius: radius / k,
                domain: [0.0, std::f64::consts::TAU],
                angle_domain: None,
            }),
            None,
            name("Circle"),
        ),
        Geo::Arc {
            center,
            x,
            y,
            radius,
            angle,
        } => {
            if !(*angle > 0.0 && *angle <= std::f64::consts::TAU + 1e-12) {
                return Err(Error::Invalid("arc angle"));
            }
            (
                Geometry::Curve(Curve::Circle {
                    center: doc(*center, k),
                    x: s::unit(*x),
                    y: s::unit(*y),
                    radius: radius / k,
                    domain: [0.0, angle.min(std::f64::consts::TAU)],
                    angle_domain: None,
                }),
                None,
                name("Arc"),
            )
        }
        Geo::Nurbs {
            degree,
            points,
            weights,
            knots,
        } => {
            let n = points.len();
            let weights = if weights.is_empty() {
                vec![1.0; n]
            } else {
                weights.clone()
            };
            let domain = [
                *knots.get(*degree).ok_or(Error::Invalid("NURBS knots"))?,
                *knots.get(n).ok_or(Error::Invalid("NURBS knots"))?,
            ];
            (
                Geometry::Curve(Curve::Nurbs(NurbsCurve {
                    degree: *degree,
                    poles: points.iter().map(|p| doc(*p, k)).collect(),
                    weights,
                    knots: knots.clone(),
                    domain,
                    periodic: false,
                    reversed: false,
                    seam: None,
                })),
                None,
                name("Curve"),
            )
        }
        Geo::Surface {
            degree,
            size,
            points,
            weights,
            knots,
        } => {
            let n = points.len();
            if n != size[0] * size[1] {
                return Err(Error::Invalid("add-on surface pole grid"));
            }
            let weights = if weights.is_empty() {
                vec![1.0; n]
            } else {
                weights.clone()
            };
            let domain = |i: usize| -> Result<[f64; 2]> {
                Ok([
                    *knots[i].get(degree[i]).ok_or(Error::Invalid("NURBS knots"))?,
                    *knots[i].get(size[i]).ok_or(Error::Invalid("NURBS knots"))?,
                ])
            };
            (
                Geometry::Surface(lamynus_core::geometry::NurbsSurface {
                    degree: *degree,
                    size: *size,
                    poles: points.iter().map(|p| doc(*p, k)).collect(),
                    weights,
                    knots: knots.clone(),
                    domain: [domain(0)?, domain(1)?],
                    periodic: [false, false],
                    reversed: false,
                }),
                None,
                name("Surface"),
            )
        }
        Geo::Trimmed {
            surface,
            loops,
            display,
        } => return trimmed_geometry(surface, loops, display.as_deref(), k),
        Geo::Brep {
            faces,
            solid,
            display,
        } => return brep_geometry(faces, *solid, display.as_deref(), k),
        Geo::Cage {
            name: n,
            vertices,
            faces,
            ..
        } => {
            if faces.is_empty()
                || faces.iter().any(|f| f.len() < 3 || f.iter().any(|&i| i as usize >= vertices.len()))
                || !vertices.iter().all(finite)
            {
                return Err(Error::Invalid("add-on cage face"));
            }
            (
                Geometry::Mesh(Mesh {
                    vertices: vertices.iter().map(|p| doc(*p, k)).collect(),
                    faces: faces.clone(),
                    normals: Vec::new(),
                    colors: Vec::new(),
                    corner_uvs: Vec::new(),
                }),
                None,
                if n.is_empty() { "SubD".into() } else { n.clone() },
            )
        }
        Geo::Mesh { meta: Some(m), .. } if m.get("lamynus_gem").is_some() => return addon_gem_geometry(m),
        Geo::Mesh {
            name: n,
            vertices,
            triangles,
            meta,
            ..
        } => {
            if triangles
                .iter()
                .flatten()
                .any(|&i| i as usize >= vertices.len())
            {
                return Err(Error::Invalid("add-on mesh index"));
            }
            (
                Geometry::Mesh(Mesh {
                    vertices: vertices.iter().map(|p| doc(*p, k)).collect(),
                    faces: triangles.iter().map(|t| t.to_vec()).collect(),
                    normals: Vec::new(),
                    colors: Vec::new(),
                    corner_uvs: Vec::new(),
                }),
                meta.clone(),
                if n.is_empty() {
                    "Mesh".into()
                } else {
                    n.clone()
                },
            )
        }
    })
}

/// An add-on stone carrying an Lamynus gem record (`lamynus_gem`): the gem the Gem Loader makes for
/// that record — Lamynus's own procedural stone (a B-Rep solid when the kernel is there), in the
/// gem's local frame, with the plain `lamynus.gem` record — so the gem cutters, F6 Gem Properties
/// and the reports read it like any other gem. [`addon_gem_placement`] places it.
fn addon_gem_geometry(meta: &Value) -> Result<(Geometry, Option<Value>, String)> {
    let record: lamynus_core::gem::GemRecord = serde_json::from_value(meta["lamynus_gem"].clone())
        .map_err(|_| Error::Invalid("add-on gem record"))?;
    record.spec.validate()?;
    let mesh = lamynus_core::gem::build_mesh(&record.spec)?;
    if !mesh.closed {
        return Err(Error::Invalid("gem mesh open"));
    }
    let name = format!("{} {}", record.spec.shape.label(), record.spec.cut.label());
    #[cfg(feature = "occt-brep")]
    let geometry = {
        let limits = lamynus_core::budget::Limits::default();
        match lamynus_kernel::gem::gem_brep(&mesh, &limits) {
            Ok(brep) => Geometry::Brep(new_brep(brep)),
            Err(_) => Geometry::Mesh(mesh.mesh),
        }
    };
    #[cfg(not(feature = "occt-brep"))]
    let geometry = Geometry::Mesh(mesh.mesh);
    Ok((geometry, Some(serde_json::to_value(&record).map_err(|_| Error::Invalid("gem record"))?), name))
}

/// The placement of an add-on stone with an Lamynus gem record: girdle centre `center`, table
/// axis `axis` and girdle `x`, in world millimetres (the Gem Loader's local frame).
fn addon_gem_placement(g: &Geo, k: f64) -> Option<Transform> {
    let Geo::Mesh { meta: Some(m), .. } = g else { return None };
    m.get("lamynus_gem")?;
    let v3 = |key: &str| -> Option<[f64; 3]> {
        let a = m.get(key)?.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
    };
    let c = doc(v3("center")?, k);
    let z = s::unit(v3("axis")?);
    let x0 = v3("x").unwrap_or([1.0, 0.0, 0.0]);
    let y = s::unit(s::cross(z, x0));
    if s::norm(y) < 0.5 || s::norm(z) < 0.5 {
        return None;
    }
    let x = s::cross(y, z);
    Some(Transform([
        [x[0], y[0], z[0], c[0]],
        [x[1], y[1], z[1], c[1]],
        [x[2], y[2], z[2], c[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]))
}

/// One add-on face for the kernel: a surface and its trim loops (lines or NURBS lying on
/// it), in document units. A plain surface is a face with no loops (the whole surface).
#[cfg(feature = "occt-brep")]
fn face_parts(g: &Geo, k: f64) -> Result<(lamynus_core::geometry::NurbsSurface, Vec<Vec<NurbsCurve>>)> {
    let (surface, loops): (&Geo, &[Vec<Geo>]) = match g {
        Geo::Trimmed { surface, loops, .. } => (surface, loops),
        Geo::Surface { .. } => (g, &[]),
        _ => return Err(Error::Invalid("a face is a surface or a trimmed surface")),
    };
    let Geometry::Surface(srf) = to_geometry(surface, k)?.0 else {
        return Err(Error::Invalid("trimmed surface base"));
    };
    let mut rings = Vec::with_capacity(loops.len());
    for ring in loops {
        let mut curves = Vec::with_capacity(ring.len());
        for g in ring {
            match to_geometry(g, k)?.0 {
                Geometry::Curve(Curve::Nurbs(c)) => curves.push(c),
                Geometry::Curve(Curve::Line { start, end, .. }) => curves.push(NurbsCurve {
                    degree: 1,
                    poles: vec![start, end],
                    weights: vec![1.0; 2],
                    knots: vec![0.0, 0.0, 1.0, 1.0],
                    domain: [0.0, 1.0],
                    periodic: false,
                    reversed: false,
                    seam: None,
                }),
                _ => return Err(Error::Invalid("trim loop curves are lines or NURBS")),
            }
        }
        rings.push(curves);
    }
    Ok((srf, rings))
}

#[cfg(feature = "occt-brep")]
thread_local! {
    /// B-Reps made for the objects being committed: their display meshes are staged with the
    /// transaction (the document keeps only the canonical source).
    static NEW_BREPS: std::cell::RefCell<Vec<lamynus_core::brep::Brep>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The document geometry of a B-Rep made by the kernel; the B-Rep waits in [`NEW_BREPS`].
#[cfg(feature = "occt-brep")]
fn new_brep(brep: lamynus_core::brep::Brep) -> lamynus_core::brep::CanonicalBrep {
    use lamynus_core::brep::BrepSourceAccess;
    let source = brep.to_canonical();
    NEW_BREPS.with(|c| c.borrow_mut().push(brep));
    source
}

/// A trimmed surface from an add-on: an exact face made by the B-Rep kernel (the loops'
/// curves are NURBS lying on the surface). A build without the kernel keeps the add-on's
/// display mesh (or the untrimmed surface).
fn trimmed_geometry(
    surface: &Geo,
    loops: &[Vec<Geo>],
    display: Option<&Geo>,
    k: f64,
) -> Result<(Geometry, Option<Value>, String)> {
    #[cfg(feature = "occt-brep")]
    {
        let _ = display;
        let (srf, rings) = face_parts(
            &Geo::Trimmed { surface: Box::new(surface.clone()), loops: loops.to_vec(), display: None },
            k,
        )?;
        let limits = lamynus_core::budget::Limits::default();
        let brep = lamynus_kernel::creation::trimmed_face(
            &srf,
            &rings,
            lamynus_kernel::creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .map_err(|e| Error::Io(format!("trimmed surface: {e}")))?;
        Ok((Geometry::Brep(new_brep(brep)), None, "Surface".into()))
    }
    #[cfg(not(feature = "occt-brep"))]
    {
        let _ = loops;
        to_geometry(display.unwrap_or(surface), k)
    }
}

/// Sewing tolerance for add-on faces (millimetres): Rhino joins edges within twice the
/// absolute tolerance (0.001 mm in jewellery templates); add-on faces are fitted to 0.001 mm.
#[cfg(feature = "occt-brep")]
const SEW_TOLERANCE_MM: f64 = 0.01;

/// A polysurface or solid from an add-on: its faces made by the B-Rep kernel and sewn into one
/// body; `solid` refuses anything but one closed solid. A build without the kernel keeps the
/// add-on's display mesh.
/// Display points one add-on body may use (a fifth of the document's point budget).
#[cfg(feature = "occt-brep")]
const ADDON_DISPLAY_POINTS: usize = 400_000;

fn brep_geometry(
    faces: &[Geo],
    solid: bool,
    display: Option<&Geo>,
    k: f64,
) -> Result<(Geometry, Option<Value>, String)> {
    #[cfg(feature = "occt-brep")]
    {
        let _ = display;
        let started = std::time::Instant::now();
        let parts = faces.iter().map(|f| face_parts(f, k)).collect::<Result<Vec<_>>>()?;
        lamynus_kernel::editing::profile("add-on faces to kernel input", started);
        let limits = lamynus_core::budget::Limits::default();
        let brep = lamynus_kernel::editing::sew_faces(
            &parts,
            solid,
            SEW_TOLERANCE_MM / k,
            lamynus_kernel::creation::DEFAULT_DEFLECTION_MM,
            &limits,
        )
        .map_err(|e| Error::Io(format!("{}: {e}", if solid { "solid" } else { "polysurface" })))?;
        // A long body (a 6 × 8 knot's strand, metres of wire) shown at 0.01 mm would take most
        // of the document's point budget: its display is redrawn coarser (the exact B-Rep stays
        // the same) until it fits in a share of the budget.
        let mut brep = brep;
        let mut deflection = lamynus_kernel::creation::DEFAULT_DEFLECTION_MM;
        while brep.display().points.len() > ADDON_DISPLAY_POINTS && deflection < 0.16 {
            // One redraw at the deflection that should fit (points grow about as
            // 1/deflection), not a halving per pass.
            let over = brep.display().points.len() as f64 / ADDON_DISPLAY_POINTS as f64;
            deflection = (deflection * over.max(2.0) * 1.2).min(0.16);
            brep = lamynus_kernel::transform_ops::transform_brep(
                &brep,
                &lamynus_core::geometry::Transform::identity(),
                deflection,
                &limits,
            )
            .map_err(|e| Error::Io(format!("{}: {e}", if solid { "solid" } else { "polysurface" })))?;
        }
        lamynus_kernel::editing::profile("add-on body total", started);
        Ok((Geometry::Brep(new_brep(brep)), None, if solid { "Solid" } else { "Polysurface" }.into()))
    }
    #[cfg(not(feature = "occt-brep"))]
    {
        let _ = (faces, solid);
        match display {
            Some(d) => to_geometry(d, k),
            None => Err(Error::Invalid("this build has no B-Rep kernel and the body has no display mesh")),
        }
    }
}

/// Most triangles a shaded preview draws (the painter sorts them every frame).
const PREVIEW_TRIANGLES: usize = 40_000;

/// Triangles (document units) that shade a reply's preview: meshes and display meshes, and
/// cages only when the reply has no smooth mesh of its own.
pub(super) fn preview_tris(preview: &[Geo], k: f64) -> Vec<[Point3; 3]> {
    fn mesh(g: &Geo, k: f64, cages: bool, out: &mut Vec<[Point3; 3]>) {
        match g {
            Geo::Mesh { vertices, triangles, .. } => {
                for t in triangles {
                    if out.len() >= PREVIEW_TRIANGLES { return; }
                    let p = |i: u32| vertices.get(i as usize).map(|v| doc(*v, k));
                    if let (Some(a), Some(b), Some(c)) = (p(t[0]), p(t[1]), p(t[2])) {
                        out.push([a, b, c]);
                    }
                }
            }
            Geo::Cage { vertices, faces, .. } if cages => {
                for f in faces {
                    for i in 1..f.len().saturating_sub(1) {
                        if out.len() >= PREVIEW_TRIANGLES { return; }
                        let p = |i: u32| vertices.get(i as usize).map(|v| doc(*v, k));
                        if let (Some(a), Some(b), Some(c)) = (p(f[0]), p(f[i]), p(f[i + 1])) {
                            out.push([a, b, c]);
                        }
                    }
                }
            }
            Geo::Brep { display: Some(d), .. } | Geo::Trimmed { display: Some(d), .. } => mesh(d, k, cages, out),
            _ => {}
        }
    }
    let cages = !preview.iter().any(|g| matches!(g, Geo::Mesh { .. } | Geo::Brep { display: Some(_), .. } | Geo::Trimmed { display: Some(_), .. }));
    let mut out = Vec::new();
    for g in preview {
        mesh(g, k, cages, &mut out);
    }
    out
}

/// Line segments (document units) that draw one preview geometry.
fn preview_lines(g: &Geo, k: f64, limits: &lamynus_core::budget::Limits) -> Vec<[Point3; 2]> {
    let strip =
        |pts: &[Point3]| -> Vec<[Point3; 2]> { pts.windows(2).map(|w| [w[0], w[1]]).collect() };
    match g {
        Geo::Line { start, end } => {
            let (a,b) = (doc(*start,k), doc(*end,k));
            if a != b && a.iter().chain(&b).all(|v| v.is_finite()) { vec![[a,b]] } else { Vec::new() }
        }
        Geo::Point { point } => {
            let p = doc(*point, k);
            let d = 0.3 / k;
            vec![
                [[p[0] - d, p[1], p[2]], [p[0] + d, p[1], p[2]]],
                [[p[0], p[1] - d, p[2]], [p[0], p[1] + d, p[2]]],
            ]
        }
        // A cage previews as its own edges (no triangle diagonals).
        Geo::Cage { vertices, faces, .. } => {
            let mut seen = std::collections::BTreeSet::new();
            faces
                .iter()
                .flat_map(|f| (0..f.len()).map(move |i| (f[i], f[(i + 1) % f.len()])))
                .filter(|&(a, b)| (a as usize) < vertices.len() && (b as usize) < vertices.len())
                .filter(|&(a, b)| seen.insert((a.min(b), a.max(b))))
                .map(|(a, b)| [doc(vertices[a as usize], k), doc(vertices[b as usize], k)])
                .collect()
        }
        Geo::Mesh {
            vertices,
            triangles,
            ..
        } => super::addon_builder::feature_edges(vertices, triangles)
            .into_iter()
            .map(|[a, b]| [doc(vertices[a], k), doc(vertices[b], k)])
            .collect(),
        // A polysurface or solid previews as its faces' boundaries (and its display mesh).
        Geo::Brep { faces, display, .. } => {
            let mut out: Vec<[Point3; 2]> = faces.iter().flat_map(|f| preview_lines(f, k, limits)).collect();
            if let Some(d) = display {
                out.extend(preview_lines(d, k, limits));
            }
            out
        }
        // A trimmed surface previews as its boundary loops (and its display mesh's edges).
        Geo::Trimmed { loops, display, .. } => {
            let mut out: Vec<[Point3; 2]> = loops
                .iter()
                .flatten()
                .flat_map(|c| preview_lines(c, k, limits))
                .collect();
            if let Some(d) = display {
                out.extend(preview_lines(d, k, limits));
            }
            out
        }
        Geo::Polyline { points, closed } => {
            let mut pts: Vec<Point3> = points.iter().map(|p| doc(*p, k)).collect();
            if *closed && pts.len() > 2 {
                pts.push(pts[0]);
            }
            strip(&pts)
        }
        other => match to_geometry(other, k) {
            Ok((Geometry::Curve(c), _, _)) => {
                lamynus_core::surface_kernel::sample_curve(&c, PREVIEW_SAMPLES, limits)
                    .map(|p| strip(&p))
                    .unwrap_or_default()
            }
            // A surface previews as a grid of isocurves.
            Ok((Geometry::Surface(srf), _, _)) => {
                let mut out = Vec::new();
                let n = 12;
                let (du, dv) = (srf.domain[0], srf.domain[1]);
                for dir in 0..2 {
                    for i in 0..=n {
                        let fixed = i as f64 / n as f64;
                        let pts: Vec<Point3> = (0..=32)
                            .filter_map(|j| {
                                let t = j as f64 / 32.0;
                                let (a, b) = if dir == 0 { (fixed, t) } else { (t, fixed) };
                                lamynus_core::surface_kernel::evaluate(
                                    &srf,
                                    du[0] + a * (du[1] - du[0]),
                                    dv[0] + b * (dv[1] - dv[0]),
                                    limits,
                                )
                                .ok()
                            })
                            .collect();
                        out.extend(strip(&pts));
                    }
                }
                out
            }
            _ => Vec::new(),
        },
    }
}

/// Read a flat Matrix stone in its own frame. Core GemRecord stones use
/// the entity placement directly and never pass through this conversion.
pub(super) fn matrix_row_stone(entity: &Entity, k: f64) -> Option<lamynus_core::settings::gems::GemStone> {
    let payload = &entity.extension(GEM_EXTENSION_SLOT)?.payload;
    let raw: Value = serde_json::from_str(payload).ok()?;
    raw.get("cut")?.as_str()?;
    let gem = gem_in_world(raw, &entity.placement, k);
    let vector = |key: &str| serde_json::from_value::<Point3>(gem.get(key)?.clone()).ok();
    let axis = vector("axis")?;
    let mut stone = lamynus_core::settings::gems::GemStone::round(
        entity.id.to_string(), doc(vector("center")?, k), gem["diameter_mm"].as_f64()?, axis,
    ).ok()?;
    if let Some(x) = vector("x") {
        stone = stone.with_north(s::cross(axis, x)).ok()?;
    }
    Some(stone)
}

/// A gem record's frame (`center`, `axis`, `x`, mm at creation) moved by the object's
/// placement, so a moved or rotated gem still reports where it really is.
/// The add-on keys (`cut`, `diameter_mm`, `center`, `axis`, `x` …) of an Lamynus gem record, so
/// add-ons read the Gem Loader's stones the way they read their own (girdle centre at the
/// local origin, table toward local +Z, before [`gem_in_world`] places them).
fn addon_keys_of_record(mut g: Value) -> Value {
    let Ok(record) = serde_json::from_value::<lamynus_core::gem::GemRecord>(g.clone()) else { return g };
    use lamynus_core::gem::{GemCut, GemShape};
    let spec = &record.spec;
    let cut = match (spec.shape, spec.cut) {
        (GemShape::Round, GemCut::Cabochon) => "cabochon_round",
        (GemShape::Oval, GemCut::Cabochon) => "cabochon_oval",
        (GemShape::EmeraldSquare, _) => "asscher",
        (shape, _) => shape.tag(),
    };
    let half = spec.girdle_mm * 0.5;
    g["cut"] = serde_json::json!(cut);
    g["diameter_mm"] = serde_json::json!(spec.length_mm.min(spec.width_mm));
    g["length_mm"] = serde_json::json!(spec.length_mm);
    g["width_mm"] = serde_json::json!(spec.width_mm);
    g["depth_mm"] = serde_json::json!(spec.crown_height_mm + spec.pavilion_depth_mm + 2.0 * half);
    g["center"] = serde_json::json!([0.0, 0.0, 0.0]);
    g["axis"] = serde_json::json!([0.0, 0.0, 1.0]);
    g["x"] = serde_json::json!([1.0, 0.0, 0.0]);
    g["material"] = serde_json::json!(record.material);
    if let Some(p) = &spec.profile {
        g["outline"] = serde_json::json!(p);
    }
    g
}

fn gem_in_world(g: Value, placement: &Transform, k: f64) -> Value {
    let mut g = if g.get("spec").is_some() && g.get("center").is_none() { addon_keys_of_record(g) } else { g };
    let read = |v: &Value| -> Option<[f64; 3]> {
        let a = v.as_array()?;
        Some([
            a.first()?.as_f64()?,
            a.get(1)?.as_f64()?,
            a.get(2)?.as_f64()?,
        ])
    };
    if let Some(c) = g.get("center").and_then(read)
        && let Ok(w) = placement.point(doc(c, k))
    {
        g["center"] = serde_json::json!(mm(w, k));
    }
    for key in ["axis", "x"] {
        if let Some(d) = g.get(key).and_then(read) {
            let m = placement.0;
            let v: [f64; 3] = std::array::from_fn(|i| (0..3).map(|j| m[i][j] * d[j]).sum());
            g[key] = serde_json::json!(s::unit(v));
        }
    }
    // Uniform scale changes the stone size too.
    let m = placement.0;
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    for key in ["diameter_mm", "length_mm", "width_mm", "depth_mm"] {
        if let Some(v) = g.get(key).and_then(Value::as_f64) {
            g[key] = serde_json::json!(v * det.abs().cbrt());
        }
    }
    g
}

/// Project the native girdle into the add-on's oriented outline, in world millimetres.
/// The document keeps the original GemRecord and its identity.
fn setting_gem_input(entity: &Entity, spec: &lamynus_core::gem::GemSpec, k: f64) -> Result<Value> {
    let place = |p: Point3| entity.placement.point(doc(p, k)).map(|w| mm(w, k));
    let center = place([0.; 3])?;
    let x = s::sub(place([1., 0., 0.])?, center);
    let y = s::sub(place([0., 1., 0.])?, center);
    let z = s::sub(place([0., 0., 1.])?, center);
    let mut normal = s::unit(s::cross(x, y));
    let height = s::dot(normal, z);
    if height == 0. || !height.is_finite() {
        return Err(Error::Invalid("gem placement"));
    }
    if height < 0. { normal = s::scale(normal, -1.); }
    let frame = lamynus_addon_geom::mesh::Frame::new(center, normal, x);
    let mut outline = Vec::new();
    for p in lamynus_core::gem::girdle_outline(spec)? {
        let local = frame.local(place(p)?);
        outline.push([local[0], local[1]]);
    }
    if height < 0. { outline.reverse(); }
    let length = spec.length_mm * s::norm(x);
    let width = spec.width_mm * s::norm(y);
    Ok(serde_json::json!({
        "cut": "custom", "outline": outline, "center": center, "axis": normal, "x": frame.x,
        "length_mm": length, "width_mm": width, "diameter_mm": length.min(width),
        "depth_mm": spec.depth_mm() * height.abs(),
    }))
}

/// Inverse of an object placement (3×4, row-major), for world → local.
pub(super) fn inverse(placement: &Transform) -> Result<[[f64; 4]; 3]> {
    let m = placement.0;
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-12 {
        return Err(Error::Invalid("object placement"));
    }
    let c = |r: usize, col: usize| {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (c1, c2) = ((col + 1) % 3, (col + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let mut inv = [[0.0; 4]; 3];
    for i in 0..3 {
        for j in 0..3 {
            inv[i][j] = c(j, i) / det;
        }
    }
    for i in 0..3 {
        inv[i][3] = -(0..3).map(|j| inv[i][j] * m[j][3]).sum::<f64>();
    }
    Ok(inv)
}

/// World add-on geometry (mm) in an object's local frame (still mm).
fn geo_in_local(g: &Geo, placement: &Transform, k: f64) -> Result<Geo> {
    let inv = inverse(placement)?;
    let p = |v: s::Vec3| -> s::Vec3 {
        let d = doc(v, k);
        let l: [f64; 3] = std::array::from_fn(|i| {
            inv[i][0] * d[0] + inv[i][1] * d[1] + inv[i][2] * d[2] + inv[i][3]
        });
        mm(l, k)
    };
    let v = |d: s::Vec3| -> s::Vec3 {
        std::array::from_fn(|i| inv[i][0] * d[0] + inv[i][1] * d[1] + inv[i][2] * d[2])
    };
    let sc = s::norm(v([1.0, 0.0, 0.0]));
    Ok(match g {
        Geo::Point { point } => Geo::Point { point: p(*point) },
        Geo::Line { start, end } => Geo::Line {
            start: p(*start),
            end: p(*end),
        },
        Geo::Polyline { points, closed } => Geo::Polyline {
            points: points.iter().map(|q| p(*q)).collect(),
            closed: *closed,
        },
        Geo::Circle {
            center,
            x,
            y,
            radius,
        } => Geo::Circle {
            center: p(*center),
            x: s::unit(v(*x)),
            y: s::unit(v(*y)),
            radius: radius * sc,
        },
        Geo::Arc {
            center,
            x,
            y,
            radius,
            angle,
        } => Geo::Arc {
            center: p(*center),
            x: s::unit(v(*x)),
            y: s::unit(v(*y)),
            radius: radius * sc,
            angle: *angle,
        },
        Geo::Nurbs {
            degree,
            points,
            weights,
            knots,
        } => Geo::Nurbs {
            degree: *degree,
            points: points.iter().map(|q| p(*q)).collect(),
            weights: weights.clone(),
            knots: knots.clone(),
        },
        Geo::Mesh {
            name,
            vertices,
            triangles,
            meta,
            layer,
        } => Geo::Mesh {
            name: name.clone(),
            vertices: vertices.iter().map(|q| p(*q)).collect(),
            triangles: triangles.clone(),
            meta: meta.clone(),
            layer: layer.clone(),
        },
        Geo::Cage { name, vertices, faces, sharpness, smooth, layer } => Geo::Cage {
            name: name.clone(),
            vertices: vertices.iter().map(|q| p(*q)).collect(),
            faces: faces.clone(),
            sharpness: sharpness.clone(),
            smooth: *smooth,
            layer: layer.clone(),
        },
        Geo::Surface {
            degree,
            size,
            points,
            weights,
            knots,
        } => Geo::Surface {
            degree: *degree,
            size: *size,
            points: points.iter().map(|q| p(*q)).collect(),
            weights: weights.clone(),
            knots: knots.clone(),
        },
        Geo::Trimmed {
            surface,
            loops,
            display,
        } => Geo::Trimmed {
            surface: Box::new(geo_in_local(surface, placement, k)?),
            loops: loops
                .iter()
                .map(|lp| lp.iter().map(|c| geo_in_local(c, placement, k)).collect::<Result<Vec<_>>>())
                .collect::<Result<_>>()?,
            display: display.as_deref().map(|d| geo_in_local(d, placement, k).map(Box::new)).transpose()?,
        },
        Geo::Brep {
            faces,
            solid,
            display,
        } => Geo::Brep {
            faces: faces.iter().map(|f| geo_in_local(f, placement, k)).collect::<Result<_>>()?,
            solid: *solid,
            display: display.as_deref().map(|d| geo_in_local(d, placement, k).map(Box::new)).transpose()?,
        },
    })
}

/// Most faces' NURBS kept for `brep_data` commands (by source hash): a command asks for the
/// same selection at every step and pointer move.
#[cfg(feature = "occt-brep")]
const FACE_CACHE: usize = 32;

/// Most faces a selected polysurface or solid may have to be sent exactly (a larger body is
/// sent as its display mesh only: reading it would hold up every step).
#[cfg(feature = "occt-brep")]
const MAX_SENT_FACES: usize = 256;

/// A B-Rep read for add-ons: its faces as exact NURBS, and whether it is one closed solid.
#[cfg(feature = "occt-brep")]
type ReadBrep = std::sync::Arc<(Vec<lamynus_kernel::face_nurbs::FaceNurbs>, bool)>;

#[cfg(feature = "occt-brep")]
thread_local! {
    static FACES: std::cell::RefCell<Vec<([u8; 32], ReadBrep)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A trimmed surface or B-Rep exactly, for `brep_data` commands: a surface with Rhino trim
/// loops (the parameter-space polygons, run along the surface) or a one-face B-Rep as
/// [`Geo::Trimmed`] (its underlying NURBS surface and trim loops from the kernel); a
/// polysurface or solid as [`Geo::Brep`] of such faces. A face that is its whole surface goes
/// as the plain [`Geo::Surface`]. `None` for anything else.
fn trimmed_in_world(entity: &Entity, k: f64) -> Option<Geo> {
    let limits = lamynus_core::budget::Limits::default();
    let placement = &entity.placement;
    let p = |q: Point3| placement.point(q).ok().map(|w| mm(w, k));
    if let Ok(Some(t)) = lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits) {
        let surface = exact_in_world(&Geometry::Surface(t.underlying.clone()), placement, k)?;
        // Each straight parameter-space segment is a curve on the surface: sampled so a loop
        // has about 256 points (a dense Rhino polygon keeps its own vertices only).
        let run = |lp: &[[f64; 2]]| -> Option<Geo> {
            let n = lp.len();
            let per = (256 / n.max(1)).clamp(1, 8);
            let mut points = Vec::with_capacity(n * per);
            for i in 0..n {
                let (a, b) = (lp[i], lp[(i + 1) % n]);
                for s in 0..per {
                    let f = s as f64 / per as f64;
                    let q = lamynus_core::surface_kernel::evaluate(&t.underlying, a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, &limits).ok()?;
                    points.push(p(q)?);
                }
            }
            Some(Geo::Polyline { points, closed: true })
        };
        let mut loops = vec![vec![run(&t.outer)?]];
        for inner in &t.inners {
            loops.push(vec![run(inner)?]);
        }
        return Some(Geo::Trimmed { surface: Box::new(surface), loops, display: None });
    }
    // The display already counts the faces, so a body too large to send is never converted.
    #[cfg(feature = "occt-brep")]
    if let Geometry::Brep(brep) = &entity.geometry
        && (1..=MAX_SENT_FACES).contains(&brep.topology().faces.len())
    {
        let read = read_brep(brep)?;
        let face = |f: &lamynus_kernel::face_nurbs::FaceNurbs| face_geo(f, &p);
        let (faces, solid) = (&read.0, read.1);
        return match faces.as_slice() {
            [one] => face(one),
            many => Some(Geo::Brep { faces: many.iter().map(face).collect::<Option<_>>()?, solid, display: None }),
        };
    }
    None
}

/// A B-Rep's faces as exact NURBS and whether it is one closed solid, read once per shape
/// (cached by its source hash).
#[cfg(feature = "occt-brep")]
fn read_brep(brep: &lamynus_core::brep::CanonicalBrep) -> Option<ReadBrep> {
    let limits = lamynus_core::budget::Limits::default();
    let key = brep.canonical_fingerprints().0;
    FACES.with(|c| c.borrow().iter().find(|(h, _)| *h == key).map(|(_, f)| f.clone())).or_else(|| {
        let faces = lamynus_kernel::face_nurbs::face_nurbs(brep, &limits).ok()?;
        let solid = faces.len() > 1 && lamynus_kernel::creation::measure(brep, &limits).is_ok_and(|m| m.solids == 1 && m.closed);
        let f: ReadBrep = std::sync::Arc::new((faces, solid));
        FACES.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= FACE_CACHE {
                c.remove(0);
            }
            c.push((key, f.clone()));
        });
        Some(f)
    })
}

/// A kernel NURBS curve in world mm (`p` maps a local point).
#[cfg(feature = "occt-brep")]
fn curve_geo(c: &lamynus_kernel::face_nurbs::NurbsCurveData, p: &dyn Fn(Point3) -> Option<s::Vec3>) -> Option<Geo> {
    Some(Geo::Nurbs {
        degree: c.degree,
        points: c.poles.iter().map(|q| p(*q)).collect::<Option<_>>()?,
        weights: c.weights.clone(),
        knots: c.knots.clone(),
    })
}

/// A kernel face in world mm: [`Geo::Trimmed`], or the plain surface when it has no loops
/// (it is its whole surface).
#[cfg(feature = "occt-brep")]
fn face_geo(f: &lamynus_kernel::face_nurbs::FaceNurbs, p: &dyn Fn(Point3) -> Option<s::Vec3>) -> Option<Geo> {
    let surface = Geo::Surface {
        degree: f.degree,
        size: f.size,
        points: f.poles.iter().map(|q| p(*q)).collect::<Option<_>>()?,
        weights: f.weights.clone(),
        knots: f.knots.clone(),
    };
    let loops = f
        .loops
        .iter()
        .map(|lp| lp.iter().map(|c| curve_geo(c, p)).collect::<Option<Vec<Geo>>>())
        .collect::<Option<Vec<_>>>()?;
    Some(if loops.is_empty() { surface } else { Geo::Trimmed { surface: Box::new(surface), loops, display: None } })
}

#[cfg(feature = "occt-brep")]
thread_local! {
    /// Edges read for picked edges, by source hash (most recent last).
    static EDGES: std::cell::RefCell<Vec<([u8; 32], std::sync::Arc<Vec<Option<lamynus_kernel::face_nurbs::NurbsCurveData>>>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The points, edges and faces of a T-Spline cage picked in Lamynus's selection, as the add-on
/// reads them (indices into the [`Geo::Cage`] it gets).
fn cage_picks<'a>(picks: impl Iterator<Item = &'a lamynus_scene::scene::Subelement>) -> Vec<SubPick> {
    use lamynus_scene::scene::Subelement;
    picks
        .filter_map(|pick| match pick {
            Subelement::MeshFace(f) => Some(SubPick { face: Some(*f as usize), ..Default::default() }),
            Subelement::MeshVertex(v) => Some(SubPick { vertex: Some(*v as usize), ..Default::default() }),
            Subelement::MeshEdge { a, b } => Some(SubPick { ends: Some([*a as usize, *b as usize]), ..Default::default() }),
            _ => None,
        })
        .collect()
}

/// The faces and edges of `entity` picked with Ctrl+Shift+click (`picks`), as the display
/// keys find them: their indices and, with the kernel, their exact geometry in world mm.
fn sub_picks(entity: &Entity, picks: &[&lamynus_scene::scene::Subelement], k: f64) -> Vec<SubPick> {
    use lamynus_scene::scene::Subelement;
    let Geometry::Brep(brep) = &entity.geometry else { return Vec::new() };
    let d = brep.topology();
    #[cfg(feature = "occt-brep")]
    let p = |q: Point3| entity.placement.point(q).ok().map(|w| mm(w, k));
    #[cfg(not(feature = "occt-brep"))]
    let _ = k;
    picks
        .iter()
        .filter_map(|pick| match pick {
            Subelement::BrepFace(key) => {
                let i = d.faces.iter().position(|f| f == key)?;
                #[cfg(feature = "occt-brep")]
                let exact = (d.faces.len() <= MAX_SENT_FACES)
                    .then(|| read_brep(brep))
                    .flatten()
                    .and_then(|r| r.0.get(i).and_then(|f| face_geo(f, &p)));
                #[cfg(not(feature = "occt-brep"))]
                let exact = None;
                Some(SubPick { face: Some(i), edge: None, exact, ..Default::default() })
            }
            Subelement::BrepEdge(key) => {
                let i = d.edges.iter().position(|e| e == key)?;
                #[cfg(feature = "occt-brep")]
                let exact = {
                    let hash = brep.canonical_fingerprints().0;
                    let edges = EDGES.with(|c| c.borrow().iter().find(|(h, _)| *h == hash).map(|(_, e)| e.clone())).or_else(|| {
                        let e = std::sync::Arc::new(lamynus_kernel::face_nurbs::edge_nurbs(brep, &lamynus_core::budget::Limits::default()).ok()?);
                        EDGES.with(|c| {
                            let mut c = c.borrow_mut();
                            if c.len() >= FACE_CACHE {
                                c.remove(0);
                            }
                            c.push((hash, e.clone()));
                        });
                        Some(e)
                    });
                    edges.and_then(|e| e.get(i).cloned().flatten()).and_then(|c| curve_geo(&c, &p))
                };
                #[cfg(not(feature = "occt-brep"))]
                let exact = None;
                Some(SubPick { face: None, edge: Some(i), exact, ..Default::default() })
            }
            _ => None,
        })
        .collect()
}

/// The exact definition of a curve or NURBS surface object, in world mm.
pub(super) fn exact_in_world(g: &Geometry, placement: &Transform, k: f64) -> Option<Geo> {
    let p = |q: Point3| placement.point(q).ok().map(|w| mm(w, k));
    let m = placement.0;
    let v = |d: Point3| -> s::Vec3 { std::array::from_fn(|i| (0..3).map(|j| m[i][j] * d[j]).sum()) };
    let sc = s::norm(v([1.0, 0.0, 0.0]));
    Some(match g {
        Geometry::Curve(Curve::Line { start, end, .. }) => Geo::Line {
            start: p(*start)?,
            end: p(*end)?,
        },
        Geometry::Curve(Curve::Circle {
            center,
            x,
            y,
            radius,
            domain,
            angle_domain,
        }) => {
            let span = angle_domain.unwrap_or(*domain);
            let angle = span[1] - span[0];
            let (c, xs, ys) = (p(*center)?, s::unit(v(*x)), s::unit(v(*y)));
            let r = radius * sc * k;
            if angle >= std::f64::consts::TAU - 1e-9 {
                Geo::Circle {
                    center: c,
                    x: xs,
                    y: ys,
                    radius: r,
                }
            } else {
                // Start the arc at its first angle.
                let (sa, ca) = span[0].sin_cos();
                let x0 = s::add(s::scale(xs, ca), s::scale(ys, sa));
                let y0 = s::cross(s::unit(s::cross(xs, ys)), x0);
                Geo::Arc {
                    center: c,
                    x: x0,
                    y: y0,
                    radius: r,
                    angle,
                }
            }
        }
        Geometry::Curve(Curve::Nurbs(n)) => Geo::Nurbs {
            degree: n.degree,
            points: n.poles.iter().map(|q| p(*q)).collect::<Option<_>>()?,
            weights: n.weights.clone(),
            knots: n.knots.clone(),
        },
        Geometry::Surface(srf) => Geo::Surface {
            degree: srf.degree,
            size: srf.size,
            points: srf.poles.iter().map(|q| p(*q)).collect::<Option<_>>()?,
            weights: srf.weights.clone(),
            knots: srf.knots.clone(),
        },
        _ => return None,
    })
}

/// A world gem record back into the object's own frame (inverse of [`gem_in_world`]).
fn record_in_local(mut g: Value, placement: &Transform, k: f64) -> Result<Value> {
    let m = placement.0;
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-12 {
        return Err(Error::Invalid("object placement"));
    }
    // Inverse of the 3×3 part by cofactors.
    let c = |r: usize, col: usize| {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (c1, c2) = ((col + 1) % 3, (col + 2) % 3);
        m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
    };
    let inv: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| c(j, i) / det));
    let mul = |v: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|i| (0..3).map(|j| inv[i][j] * v[j]).sum())
    };
    let read = |v: &Value| -> Option<[f64; 3]> {
        let a = v.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
    };
    if let Some(cw) = g.get("center").and_then(read) {
        let w = doc(cw, k);
        let d = [w[0] - m[0][3], w[1] - m[1][3], w[2] - m[2][3]];
        g["center"] = serde_json::json!(mm(mul(d), k));
    }
    for key in ["axis", "x"] {
        if let Some(d) = g.get(key).and_then(read) {
            g[key] = serde_json::json!(s::unit(mul(d)));
        }
    }
    let scale = det.abs().cbrt();
    for key in ["diameter_mm", "length_mm", "width_mm", "depth_mm"] {
        if let Some(v) = g.get(key).and_then(Value::as_f64) {
            g[key] = serde_json::json!(v / scale);
        }
    }
    Ok(g)
}

/// Where each object's pieces sit in the published scene (`Scene::objects`), made once per
/// scene: an add-on step looks up only the picked objects instead of walking the whole
/// document's scene on every click and pointer move.
#[derive(Default)]
pub(super) struct SceneRoots {
    key: Option<(u64, usize, usize)>,
    map: std::collections::HashMap<lamynus_core::identity::ObjectId, Vec<usize>>,
}

impl Controller {
    /// Show the cage points, edges or faces an add-on named once its command finished, as
    /// Lamynus's own T-Spline selection (each named cage's picks are replaced).
    fn apply_addon_sub_select(&mut self, picks: &[s::SubSelect], seen: &std::collections::BTreeSet<lamynus_core::identity::ObjectId>) -> Result<()> {
        use lamynus_scene::scene::Subelement;
        let scene = self.scene.as_ref().ok_or(Error::Missing("T-Spline scene"))?;
        let epoch = self.coordinator.epoch();
        let mut additions = Vec::new();
        let mut roots = std::collections::BTreeSet::new();
        for pick in picks {
            let Some(id) = self.selection.iter().chain(seen.iter()).copied().find(|o| o.to_string() == pick.id) else {
                continue;
            };
            let Some(entity) = self.document().entities.get(&id).filter(|e| lamynus_core::model::is_tspline_box_cage(e)) else {
                continue;
            };
            let Geometry::Mesh(mesh) = &entity.geometry else { continue };
            let Some(object) = scene.objects.iter().find(|o| o.root == id && o.path.is_empty()) else { continue };
            roots.insert(id);
            let (nv, nf) = (mesh.vertices.len(), mesh.faces.len());
            for p in &pick.picks {
                let subset = match (p.face, p.vertex, p.ends) {
                    (Some(f), _, _) if f < nf => Subelement::MeshFace(f as u32),
                    (_, Some(v), _) if v < nv => Subelement::MeshVertex(v as u32),
                    (_, _, Some([a, b])) if a < nv && b < nv && a != b => {
                        Subelement::MeshEdge { a: a.min(b) as u32, b: a.max(b) as u32 }
                    }
                    _ => continue,
                };
                additions.push(super::SelectedSubobject { root: id, path: Vec::new(), subset, source: object.source, world_epoch: epoch });
            }
        }
        if roots.is_empty() {
            return Ok(());
        }
        let same = |a: &super::SelectedSubobject, b: &super::SelectedSubobject| a.root == b.root && a.path == b.path && a.subset == b.subset;
        let wanted = additions.clone();
        let mut fresh: Vec<super::SelectedSubobject> = Vec::new();
        for a in additions {
            if !fresh.iter().any(|f| same(f, &a)) && !self.subselection().iter().any(|r| same(r, &a)) {
                fresh.push(a);
            }
        }
        self.update_cage_subselection(fresh, |r| !roots.contains(&r.root) || wanted.iter().any(|w| same(w, r)))
    }

    /// The scene objects of the selection, in scene order (as a walk over the scene gives them).
    fn selected_scene_objects<'a>(
        &self,
        scene: &'a lamynus_scene::scene::Scene,
    ) -> Vec<&'a lamynus_scene::scene::SceneObject> {
        let key = (scene.epoch, scene.objects.as_ptr() as usize, scene.objects.len());
        let mut roots = self.scene_roots.lock().unwrap_or_else(|e| e.into_inner());
        // In pick order (Rhino: sections, profiles, rails are used in the order picked).
        let mut ordered = self.selected_ordered();
        // Picking Artwork on the last page must not detach the signet that
        // was selected on the first page. Re-read its current scene geometry.
        if let Some(id) = self.addon_builder.as_ref().and_then(|b| b.award_source) {
            ordered.retain(|root| *root != id);
            ordered.insert(0, id);
        }
        // The two Pattern boxes can be filled from successive, disjoint picks.
        // Only reuse ids actually seen in this session. Never trust arbitrary CMD ids.
        if let Some(s) = self.addon_session.as_ref().filter(|s| s.code == "BuilderPatternBuilder")
            && let Some(b) = self.addon_builder.as_ref()
        {
            let mut roots: std::collections::BTreeSet<_> = ordered.iter().copied().collect();
            for key in ["pat_set1_ids", "pat_set2_ids"] {
                if let Some(lamynus_addons::settings::SettingValue::Str(raw)) = b.value(key) {
                    let ids: std::collections::BTreeSet<_> = raw.split(',').map(str::trim).collect();
                    for &id in &s.seen {
                        if ids.contains(id.to_string().as_str()) && roots.insert(id) {
                            ordered.push(id);
                        }
                    }
                }
            }
        }
        let lookup = |roots: &SceneRoots| -> Option<Vec<usize>> {
            let mut at = Vec::new();
            for id in &ordered {
                for &i in roots.map.get(id).map_or(&[][..], |v| &v[..]) {
                    // A stale table (same key, other objects) is never trusted.
                    if scene.objects.get(i).is_none_or(|o| o.root != *id) {
                        return None;
                    }
                    at.push(i);
                }
            }
            Some(at)
        };
        let found = if roots.key == Some(key) { lookup(&roots) } else { None };
        let mut at = match found {
            Some(at) => at,
            None => {
                roots.map.clear();
                for (i, object) in scene.objects.iter().enumerate() {
                    roots.map.entry(object.root).or_default().push(i);
                }
                roots.key = Some(key);
                lookup(&roots).unwrap_or_default()
            }
        };
        at.into_iter().map(|i| &scene.objects[i]).collect()
    }

    pub fn addon_session(&self) -> Option<&AddonSession> {
        self.addon_session.as_ref()
    }

    /// Whether the open session is waiting for a viewport click.
    pub fn session_wants_point(&self) -> bool {
        self.addon_session
            .as_ref()
            .is_some_and(|s| matches!(s.reply.want, Want::Point | Want::Number))
    }

    /// A coordinate prompt, as distinct from a numeric prompt that also accepts
    /// viewport input. Nested point aids must not consume number-only input.
    pub fn session_wants_coordinate(&self) -> bool {
        self.addon_session.as_ref().is_some_and(|session| matches!(session.reply.want, Want::Point))
    }

    pub(super) fn boolean_definitions_current(&self, definitions: &BooleanDefinitions) -> bool {
        definitions.iter().all(|(id, revision)| self.document().definitions.get(id).is_some_and(|definition| definition.revision == *revision))
    }

    pub(super) fn invalidate_boolean_preview(&mut self) {
        if let Some(session) = self.addon_session.as_mut() {
            session.lines.clear();
            session.hover_lines.clear();
            session.tris.clear();
            session.reply.preview.clear();
            session.selection_seen = self.selection_revision.wrapping_sub(1);
        }
    }

    pub(super) fn accept_boolean_worker_preview(&mut self, mut reply: Reply) -> Result<()> {
        // Preview does not publish the retained exact results.
        reply.replace = Vec::new();
        reply.delete = Vec::new();
        let k = self.document().page_unit.factor();
        let mut lines = Vec::new();
        lines.try_reserve_exact(reply.preview.len()).map_err(|_| Error::Budget("Boolean preview lines"))?;
        for geometry in &reply.preview {
            let Geo::Line { start, end } = geometry else { return Err(Error::Invalid("Boolean preview geometry")); };
            lines.push([doc(*start, k), doc(*end, k)]);
        }
        let session = self.addon_session.as_mut().ok_or(Error::Stale("Boolean preview session"))?;
        session.lines = lines;
        session.hover_lines.clear();
        session.reply.prompt = reply.prompt;
        session.reply.preview = reply.preview;
        session.reply.error = None;
        Ok(())
    }

    fn boolean_selection_definitions(&self) -> Result<BooleanDefinitions> {
        let mut all = BooleanDefinitions::new();
        for id in &self.selection {
            let entity = self.document().entities.get(id).ok_or(Error::Missing("Boolean source"))?;
            if let Some((_, _, definitions)) = boolean_mesh_source(self.document(), entity, self.coordinator.limits().max_depth)? {
                all.extend(definitions);
            }
        }
        Ok(all)
    }

    fn command_uses_ring_rail(code: &str) -> bool {
        matches!(
            code,
            "BuilderEternity" | "BuilderSignet" | "BuilderRaised" | "Builder_Rope"
                | "ClayooCreationSignetRing" | "ClayooCreationRing"
                | "BuilderOutsideRingRail"
                | "BuilderCustomRail"
                | "BuilderCustomRailAdvanced"
                | "BuilderProfilePlacer"
                | "BuilderPullToRail"
                | "BuilderResize"
        )
    }

    fn ring_rail_tier(&self, entity: &Entity, k: f64) -> Option<u8> {
        let Geometry::Curve(curve) = &entity.geometry else {
            return None;
        };
        if entity.extensions.keys().any(|key| key.contains("ring_rail")) {
            return Some(0);
        }
        let lower = entity.label.to_ascii_lowercase();
        if lower.contains("ring rail") || lower.contains("finger rail") || lower.contains("ring_rail")
        {
            return Some(1);
        }
        if let Curve::Circle {
            center,
            x,
            y,
            radius,
            ..
        } = curve
        {
            let m = entity.placement.0;
            let rot = |d: Point3| -> s::Vec3 {
                std::array::from_fn(|i| (0..3).map(|j| m[i][j] * d[j]).sum())
            };
            let c_w = entity.placement.point(*center).ok().map(|p| mm(p, k))?;
            let sc = s::norm(rot([1.0, 0.0, 0.0]));
            let r_mm = *radius * sc * k;
            let n = s::unit(s::cross(s::unit(rot(*x)), s::unit(rot(*y))));
            let origin_dist = (c_w[0] * c_w[0] + c_w[1] * c_w[1] + c_w[2] * c_w[2]).sqrt();
            if origin_dist <= 0.5 && (4.0..=30.0).contains(&r_mm) && n[1].abs() >= 0.99 {
                return Some(2);
            }
        }
        None
    }

    fn document_ring_rail_id(&self, k: f64) -> Option<lamynus_core::identity::ObjectId> {
        self.document()
            .entities
            .iter()
            .filter_map(|(id, entity)| self.ring_rail_tier(entity, k).map(|tier| (tier, *id)))
            .min_by_key(|(tier, id)| (*tier, *id))
            .map(|(_, id)| id)
    }

    fn selected_from_curve_entity(
        &self,
        id: lamynus_core::identity::ObjectId,
        entity: &Entity,
        k: f64,
    ) -> Result<Option<Selected>> {
        let Geometry::Curve(curve) = &entity.geometry else {
            return Ok(None);
        };
        let limits = *self.coordinator.limits();
        let samples = lamynus_core::surface_kernel::sample_curve(curve, 128, &limits)?;
        let mut points = Vec::with_capacity(samples.len());
        let mut bbox = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        for q in samples {
            let w = mm(entity.placement.point(q)?, k);
            for axis in 0..3 {
                bbox[0][axis] = bbox[0][axis].min(w[axis]);
                bbox[1][axis] = bbox[1][axis].max(w[axis]);
            }
            points.push(w);
        }
        let mut closed = false;
        if points.len() > 2 && s::dist(points[0], points[points.len() - 1]) <= 1e-6 {
            closed = true;
            points.pop();
        } else if matches!(curve, Curve::Circle { .. }) {
            closed = true;
        }
        Ok(Some(Selected {
            id: id.to_string(),
            kind: "curve".into(),
            name: entity.label.clone(),
            bbox,
            points,
            closed,
            gem: None,
            mesh: None,
            exact: exact_in_world(&entity.geometry, &entity.placement, k),
            sub: Vec::new(),
        }))
    }

    /// The selection as add-ons see it (world millimetres).
    fn session_selection(&self, k: f64, session: &AddonSession) -> Result<Vec<Selected>> {
        use lamynus_scene::scene::RenderBuffers;
        if let Some(edit) = &session.profile_edit {
            self.document().resolve(&edit.target)?;
            if let Some(peer) = &edit.partner { self.document().resolve(peer)?; }
            return edit.rails.iter().map(|stamp| {
                let rail = self.document().resolve(stamp)?;
                self.selected_from_curve_entity(stamp.object, rail, k)?.ok_or(Error::Missing("profile rail"))
            }).collect();
        }
        let boolean_source = session.code == "BuilderBooleanBuilder";
        let object_checker = session.code == "BuilderObjectChecker";
        let mesh_data = session.mesh_data && session.code != lamynus_surfaces::SHRINK;
        let brep_data = session.brep_data;
        let mut out: Vec<Selected> = Vec::new();
        let mut triangles_sent = 0usize;
        if session.code == "BuilderOutsideRingRail" && matches!(session.owner.as_str(),"lamynus_matrix"|"lamynus_tools") {
            let explicit = self.selected_ordered().into_iter().find(|id| self.document().entities.get(id)
                .is_some_and(|e| self.ring_rail_tier(e,k).is_some() || matches!(e.geometry,Geometry::Curve(Curve::Circle{..}))));
            let id = match explicit {Some(id)=>Some(id), None=>self.current_ring_rail()?.or_else(||self.document_ring_rail_id(k))};
            if let Some(id)=id && let Some(e)=self.document().entities.get(&id) {
                return Ok(self.selected_from_curve_entity(id,e,k)?.into_iter().collect());
            }
            return Ok(Vec::new());
        }
        let auto_rail = (Self::command_uses_ring_rail(&session.code)
            && !self.selection.iter().any(|id| {
                self.document()
                    .entities
                    .get(id)
                    .is_some_and(|e| self.ring_rail_tier(e, k).is_some())
            }))
        .then(|| self.document_ring_rail_id(k))
        .flatten();
        // Nothing picked (and no auto-supplied Ring Rail): nothing to walk.
        let bound_inputs = session.code == "BuilderPatternBuilder"
            || self.addon_builder.as_ref().is_some_and(|b| b.award_source.is_some());
        let drape_scene = session.code == lamynus_surfaces::DRAPE && self.selection.is_empty();
        if self.selection.is_empty() && auto_rail.is_none() && !bound_inputs && !drape_scene {
            return Ok(out);
        }
        let mut index = std::collections::BTreeMap::new();
        if let Some(scene) = self.scene.as_ref()
            && (!self.selection.is_empty() || bound_inputs || drape_scene)
        {
            let objects = if drape_scene {
                scene.objects.iter().filter(|o| o.visible && o.selectable).collect()
            } else {
                self.selected_scene_objects(scene)
            };
            for object in objects {
                if out.len() >= MAX_SELECTION {
                    continue;
                }
                let Some(entity) = self.document().entities.get(&object.root) else {
                    continue;
                };
                let slot = *index.entry(object.root).or_insert_with(|| {
                    let kind = match &entity.geometry {
                        Geometry::Curve(_) => "curve",
                        Geometry::Mesh(_) => "mesh",
                        Geometry::Point(_) => "point",
                        Geometry::Brep(_) | Geometry::NativeBrep(_) => "brep",
                        Geometry::Surface(_) => "surface",
                        _ => "other",
                    };
                    let gem = entity
                        .extension(GEM_EXTENSION_SLOT)
                        .and_then(|x| serde_json::from_str::<Value>(&x.payload).ok())
                        .map(|g| gem_in_world(g, &entity.placement, k));
                    let mut exact = if let Some(cage) = cage_in_world(entity, k) {
                        Some(cage)
                    } else if brep_data {
                        trimmed_in_world(entity, k)
                            .or_else(|| exact_in_world(&entity.geometry, &entity.placement, k))
                    } else {
                        exact_in_world(&entity.geometry, &entity.placement, k)
                    };
                    #[cfg(feature = "occt-brep")]
                    if object_checker && exact.is_none() {
                        let limits = lamynus_core::budget::Limits::default();
                        match &entity.geometry {
                            Geometry::Brep(brep) => {
                                if let Ok(m) = lamynus_kernel::creation::measure(brep, &limits) {
                                    exact = Some(Geo::Brep {
                                        faces: Vec::new(),
                                        solid: m.solids >= 1 && m.closed,
                                        display: None,
                                    });
                                }
                            }
                            Geometry::NativeBrep(native) => {
                                let tol = self.document().effective_tolerance().map(|t| t.absolute_mm).unwrap_or(0.001);
                                if let Ok(m) = lamynus_kernel::creation::measure_native_3dm_cancellable_admitted(
                                    &native.payload,
                                    tol,
                                    &limits,
                                    &Default::default(),
                                    |_, _| Ok(()),
                                ) {
                                    exact = Some(Geo::Brep {
                                        faces: Vec::new(),
                                        solid: m.solids >= 1 && m.closed,
                                        display: None,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                    out.push(Selected {
                        id: object.root.to_string(),
                        kind: kind.into(),
                        name: entity.label.clone(),
                        bbox: [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]],
                        points: Vec::new(),
                        closed: false,
                        gem,
                        mesh: None,
                        exact,
                        sub: if lamynus_core::model::is_tspline_box_cage(entity) {
                            cage_picks(self.subselection().iter().filter(|r| r.root == object.root && r.path.is_empty()).map(|r| &r.subset))
                        } else if brep_data {
                            let picks: Vec<&lamynus_scene::scene::Subelement> = self
                                .subselection()
                                .iter()
                                .filter(|r| r.root == object.root)
                                .map(|r| &r.subset)
                                .collect();
                            sub_picks(entity, &picks, k)
                        } else {
                            Vec::new()
                        },
                    });
                    out.len() - 1
                });
                let Ok(t) = object.display_transform() else {
                    continue;
                };
                let (points, is_curve) = match object.buffers.as_ref() {
                    RenderBuffers::Curve { points, .. } => (points, true),
                    RenderBuffers::Points { points, .. } => (points, false),
                    RenderBuffers::Mesh { vertices, .. } => (vertices, false),
                };
                let sel = &mut out[slot];
                let use_raw_mesh_source =
                    object_checker && matches!(&entity.geometry, Geometry::Mesh(_));
                if mesh_data
                    && !boolean_source
                    && !use_raw_mesh_source
                    && let RenderBuffers::Mesh { triangles, .. } = object.buffers.as_ref()
                    && triangles_sent + triangles.len() <= MAX_SELECTION_TRIANGLES
                {
                    triangles_sent += triangles.len();
                    let mesh = sel.mesh.get_or_insert_with(Default::default);
                    let base = mesh.vertices.len() as u32;
                    mesh.vertices.extend(
                        points
                            .iter()
                            .map(|p| t.point(*p).map(|w| mm(w, k)).unwrap_or(mm(*p, k))),
                    );
                    mesh.triangles.extend(
                        triangles
                            .iter()
                            .map(|(tri, _)| [tri[0] + base, tri[1] + base, tri[2] + base]),
                    );
                }
                for p in points {
                    let Ok(w) = t.point(*p) else { continue };
                    let w = mm(w, k);
                    for i in 0..3 {
                        sel.bbox[0][i] = sel.bbox[0][i].min(w[i]);
                        sel.bbox[1][i] = sel.bbox[1][i].max(w[i]);
                    }
                    if is_curve && sel.points.len() < 4096 {
                        sel.points.push(w);
                    }
                }
            }
        } else {
            // Headless / pre-scene fallback for tests or newly inserted curves without scene buffers.
            for id in self.selected_ordered() {
                if out.len() >= MAX_SELECTION {
                    break;
                }
                let Some(entity) = self.document().entities.get(&id) else {
                    continue;
                };
                if let Some(sel) = self.selected_from_curve_entity(id, entity, k)? {
                    index.insert(id, out.len());
                    out.push(sel);
                } else if matches!(&entity.geometry, Geometry::Mesh(_))
                    && (mesh_data || boolean_source || object_checker)
                    && let Some((mesh, placement, _)) =
                        boolean_mesh_source(self.document(), entity, self.coordinator.limits().max_depth)?
                {
                    let source = boolean_source_mesh(
                        mesh,
                        &placement,
                        k,
                        self.document().effective_tolerance()?.absolute_mm,
                        None,
                    )?;
                    let mut bbox = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
                    for p in &source.vertices {
                        for axis in 0..3 {
                            bbox[0][axis] = bbox[0][axis].min(p[axis]);
                            bbox[1][axis] = bbox[1][axis].max(p[axis]);
                        }
                    }
                    index.insert(id, out.len());
                    out.push(Selected {
                        id: id.to_string(),
                        kind: "mesh".into(),
                        name: entity.label.clone(),
                        bbox,
                        points: Vec::new(),
                        closed: false,
                        gem: None,
                        mesh: Some(source),
                        exact: exact_in_world(&entity.geometry, &entity.placement, k),
                        sub: Vec::new(),
                    });
                } else if matches!(&entity.geometry, Geometry::Brep(_)) {
                    let mut exact = if brep_data {
                        trimmed_in_world(entity, k)
                            .or_else(|| exact_in_world(&entity.geometry, &entity.placement, k))
                    } else {
                        exact_in_world(&entity.geometry, &entity.placement, k)
                    };
                    #[cfg(feature = "occt-brep")]
                    if object_checker && exact.is_none() {
                        let limits = lamynus_core::budget::Limits::default();
                        match &entity.geometry {
                            Geometry::Brep(brep) => {
                                if let Ok(m) = lamynus_kernel::creation::measure(brep, &limits) {
                                    exact = Some(Geo::Brep {
                                        faces: Vec::new(),
                                        solid: m.solids >= 1 && m.closed,
                                        display: None,
                                    });
                                }
                            }
                            Geometry::NativeBrep(native) => {
                                let tol = self.document().effective_tolerance().map(|t| t.absolute_mm).unwrap_or(0.001);
                                if let Ok(m) = lamynus_kernel::creation::measure_native_3dm_cancellable_admitted(
                                    &native.payload,
                                    tol,
                                    &limits,
                                    &Default::default(),
                                    |_, _| Ok(()),
                                ) {
                                    exact = Some(Geo::Brep {
                                        faces: Vec::new(),
                                        solid: m.solids >= 1 && m.closed,
                                        display: None,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                    index.insert(id, out.len());
                    out.push(Selected {
                        id: id.to_string(),
                        kind: "brep".into(),
                        name: entity.label.clone(),
                        bbox: [[0.0; 3]; 2],
                        points: Vec::new(),
                        closed: false,
                        gem: None,
                        mesh: None,
                        exact,
                        sub: Vec::new(),
                    });
                }
            }
        }
        if object_checker {
            let tol = self.document().effective_tolerance()?.absolute_mm;
            for (id, slot) in &index {
                let Some(entity) = self.document().entities.get(id) else {
                    continue;
                };
                match &entity.geometry {
                    Geometry::Mesh(_) => {
                        if let Some((mesh, placement, _)) = boolean_mesh_source(
                            self.document(),
                            entity,
                            self.coordinator.limits().max_depth,
                        )? {
                            let source = boolean_source_mesh(mesh, &placement, k, tol, None)?;
                            out[*slot].mesh = Some(source);
                        }
                    }
                    Geometry::Brep(_) | Geometry::NativeBrep(_) => {
                        if let Some(m) = out[*slot].mesh.as_mut() {
                            *m = weld_selected_mesh(m, 1e-5);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(rail_id) = auto_rail
            && !index.contains_key(&rail_id)
            && let Some(entity) = self.document().entities.get(&rail_id)
            && let Some(sel) = self.selected_from_curve_entity(rail_id, entity, k)?
        {
            out.push(sel);
        }
        if session.code == "BuilderObjectOnCrv" {
            // Measure the actual table in world mm, including any existing placement scale.
            for (id, slot) in &index {
                let entity = &self.document().entities[id];
                if let Some(record) = lamynus_core::gem::gem_record(entity) {
                    let h = record.spec.crown_height_mm + record.spec.girdle_mm * 0.5;
                    let table = mm(entity.placement.point(doc([0., 0., h], k))?, k);
                    let center = mm(entity.placement.point([0.; 3])?, k);
                    out[*slot].gem = Some(serde_json::json!({"table":table,"center":center}));
                }
            }
        }
        if session.uses_setting_gems() {
            for (id, slot) in &index {
                let entity = &self.document().entities[id];
                if let Some(record) = lamynus_core::gem::gem_record_in(self.document(), *id) {
                    let mut input = setting_gem_input(entity, &record.spec, k)?;
                    input["material"] = Value::String(record.material);
                    if let Some(styles) = entity.extension(SETTING_STYLES_SLOT) {
                        input["styles"] = serde_json::from_str(&styles.payload)
                            .map_err(|_| Error::Invalid("setting styles"))?;
                    }
                    out[*slot].gem = Some(input);
                }
            }
        }
        if session.code == lamynus_curve_tools::FILLET_CORNERS {
            // Display samples have no corner semantics. Recover only connected
            // straight segments, including their placement and traversal order.
            for (id, slot) in &index {
                let entity = &self.document().entities[id];
                let Geometry::Curve(curve @ Curve::Polycurve { .. }) = &entity.geometry else { continue };
                let limits = self.coordinator.limits();
                let [a, b] = lamynus_core::curve_ops::curve_endpoints(curve, limits)?;
                let closed = s::dist(entity.placement.point(a)?, entity.placement.point(b)?) <= 1e-7;
                let placed = if closed {
                    lamynus_core::slab::placed_closed_polyline
                } else {
                    lamynus_core::slab::placed_open_polyline
                };
                let mut points = match placed(curve, entity.placement, limits) {
                    Ok(points) => points,
                    Err(Error::Unsupported(_)) => continue,
                    Err(error) => return Err(error),
                };
                if closed { points.pop(); }
                for p in &mut points { *p = mm(*p, k); }
                let sel = &mut out[*slot];
                sel.closed = closed;
                sel.points.clone_from(&points);
                sel.exact = Some(Geo::Polyline { points, closed });
            }
        }
        // Builders consuming a source mesh need the original world vertices, not
        // viewport tessellation or a BRep's display triangles.
        if boolean_source || matches!(session.code.as_str(),"BuilderMesh"|"BuilderMeshReducer"|"BuilderSurfaceInset"|"BuilderCenterLine") {
            for (id, slot) in &index {
                if !boolean_source && out[*slot].kind!="mesh" {continue;}
                let sel = &mut out[*slot];
                let entity = self.document().entities.get(id).ok_or(Error::Missing("Boolean source"))?;
                let Some((mesh, placement, _)) = boolean_mesh_source(self.document(), entity, self.coordinator.limits().max_depth)? else { continue };
                let source = boolean_source_mesh(mesh, &placement, k, self.document().effective_tolerance()?.absolute_mm, None)?;
                sel.kind = "mesh".into();
                triangles_sent = triangles_sent.checked_add(source.triangles.len()).ok_or(Error::Overflow("Boolean selection triangles"))?;
                if triangles_sent > MAX_SELECTION_TRIANGLES { return Err(Error::Budget("Boolean selection triangles")); }
                sel.bbox = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
                for p in &source.vertices { for axis in 0..3 {
                    sel.bbox[0][axis] = sel.bbox[0][axis].min(p[axis]);
                    sel.bbox[1][axis] = sel.bbox[1][axis].max(p[axis]);
                }}
                sel.mesh = Some(source);
            }
        }
        for sel in &mut out {
            if sel.kind == "curve" && sel.points.len() > 2 {
                let (a, b) = (sel.points[0], sel.points[sel.points.len() - 1]);
                if s::dist(a, b) <= 1e-6 {
                    sel.closed = true;
                    sel.points.pop();
                }
            }
        }
        if matches!(session.code.as_str(),"BuilderMesh"|"BuilderFourProfile"|"BuilderProfilePlacer"|"BuilderObjectOnCrv"|"BuilderCustomRail"|"BuilderCustomRailAdvanced"|"gvSmartBlend"|"BuilderBooleanBuilder") {
            let order:std::collections::BTreeMap<_,_>=self.selected_ordered().into_iter()
                .enumerate().map(|(i,id)|(id.to_string(),i)).collect();
            out.sort_by_key(|s|order.get(&s.id).copied().unwrap_or(usize::MAX));
        }
        if matches!(session.code.as_str(),"gvSmartTargetAdd"|"gvSmartBlend"|"gvSmartMSR") {
            let targets:std::collections::BTreeSet<_>=index.keys().filter(|id|self.document().entities.get(id)
                .is_some_and(|s|s.extension("lamynus.smart_target").is_some())).map(|id|id.to_string()).collect();
            out.retain(|s|targets.contains(&s.id));
        }
        Ok(out)
    }

    /// Lines (document units) of the selection under each transform, for Move/Rotate previews.
    fn transformed_selection_lines(&self, reply: &Reply, k: f64) -> Vec<[Point3; 2]> {
        let matrices = &reply.preview_transforms;
        use lamynus_scene::scene::RenderBuffers;
        let mut lines = Vec::new();
        // Most commands preview no transform: skip the walk over the scene.
        if matrices.is_empty() {
            return lines;
        }
        let Some(scene) = self.scene.as_ref() else {
            return lines;
        };
        let groups = reply.state.get("pattern_groups")
            .and_then(|v| serde_json::from_value::<(Vec<String>, Vec<String>, Vec<[f64; 16]>)>(v.clone()).ok());
        let second: Vec<Transform> = groups.iter().flat_map(|(_, _, ms)| ms)
            .filter_map(|m| to_transform(m, k).ok()).collect();
        let transforms: Vec<Transform> = matrices
            .iter()
            .filter_map(|m| to_transform(m, k).ok())
            .collect();
        for object in self.selected_scene_objects(scene) {
            let transforms = if let Some((a, b, _)) = &groups {
                let id = object.root.to_string();
                if a.contains(&id) { &transforms } else if b.contains(&id) { &second } else { continue; }
            } else {
                &transforms
            };
            if lines.len() > 200_000 {
                continue;
            }
            let Ok(display) = object.display_transform() else {
                continue;
            };
            let world: Vec<Point3> = match object.buffers.as_ref() {
                RenderBuffers::Curve { points, .. } => points
                    .iter()
                    .filter_map(|p| display.point(*p).ok())
                    .collect(),
                RenderBuffers::Points { points, .. }
                | RenderBuffers::Mesh {
                    vertices: points, ..
                } => {
                    // Bounding box edges stand for a mesh or a point cloud.
                    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                    for p in points {
                        if let Ok(w) = display.point(*p) {
                            for i in 0..3 {
                                lo[i] = lo[i].min(w[i]);
                                hi[i] = hi[i].max(w[i]);
                            }
                        }
                    }
                    if !lo[0].is_finite() {
                        continue;
                    }
                    let c = |i: usize| -> Point3 {
                        [
                            if i & 1 == 0 { lo[0] } else { hi[0] },
                            if i & 2 == 0 { lo[1] } else { hi[1] },
                            if i & 4 == 0 { lo[2] } else { hi[2] },
                        ]
                    };
                    for t in transforms {
                        for (a, b) in [
                            (0, 1),
                            (1, 3),
                            (3, 2),
                            (2, 0),
                            (4, 5),
                            (5, 7),
                            (7, 6),
                            (6, 4),
                            (0, 4),
                            (1, 5),
                            (2, 6),
                            (3, 7),
                        ] {
                            if let (Ok(p), Ok(q)) = (t.point(c(a)), t.point(c(b))) {
                                lines.push([p, q]);
                            }
                        }
                    }
                    continue;
                }
            };
            for t in transforms {
                let pts: Vec<Point3> = world.iter().filter_map(|p| t.point(*p).ok()).collect();
                lines.extend(pts.windows(2).map(|w| [w[0], w[1]]));
            }
        }
        lines
    }

    /// Start an interactive add-on command.
    pub(super) fn start_addon_session(&mut self, code: &str, label: &str) -> Result<()> {
        let owner = self
            .addons
            .as_ref()
            .and_then(|h| {
                h.lock()
                    .ok()
                    .and_then(|h| h.owner_of(code).map(str::to_owned))
            })
            .ok_or(Error::Unsupported("add-on command"))?;
        let mesh_data = self
            .addons
            .as_ref()
            .and_then(|h| h.lock().ok()?.command_info(code))
            .is_some_and(|i| i.command.mesh_data);
        let brep_data = self
            .addons
            .as_ref()
            .and_then(|h| h.lock().ok()?.command_info(code))
            .is_some_and(|i| i.command.brep_data);
        self.start_interactive_session(code, label, owner, mesh_data, brep_data)
    }

    pub(crate) fn can_reverse_boolean(&self) -> bool {
        !self.selection.is_empty() && self.selection.len() <= MAX_SELECTION
            && self.selection.iter().all(|id| self.document().entities.get(id).is_some_and(|e|
                e.extension(GEM_EXTENSION_SLOT).is_none() && matches!(e.geometry, Geometry::Mesh(_))))
            && self.is_available("BuilderBooleanBuilder")
    }

    pub(super) fn begin_reverse_boolean(&mut self) -> Result<()> {
        if !self.can_reverse_boolean() { return Err(Error::Invalid("Select mesh cutters first")); }
        let count = self.selection.len();
        self.start_addon_session("BuilderBooleanBuilder", "Boolean Difference")?;
        // Capture and stamp the cutters through the builder's normal first-group validation.
        let result = (|| {
            let session = self.addon_session.as_mut().ok_or(Error::Missing("Boolean session"))?;
            if !matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_boolean_builder") {
                return Err(Error::Unsupported("Reverse Boolean provider"));
            }
            session.reverse_boolean = true;
            self.session_step(Input::Enter)?;
            if self.addon_session.as_ref().is_none_or(|s| s.boolean_sources.len() != count) {
                return Err(Error::Invalid("Boolean cutter selection"));
            }
            self.clear_selection();
            self.session_step(Input::Selection)
        })();
        if result.is_err() { self.cancel_addon_session(); }
        result
    }

    pub(super) fn start_mesh_outline(&mut self) -> Result<()> {
        self.start_interactive_session("MeshOutline", "Mesh Outline", "lamynus".into(), false, false)
    }

    pub(super) fn start_reduce_mesh(&mut self) -> Result<()> {
        self.start_interactive_session("ReduceMesh", "Reduce Mesh", "lamynus".into(), false, false)
    }

    pub(super) fn start_mesh_boolean(&mut self, op: super::mesh_boolean::MeshBoolean) -> Result<()> {
        self.start_interactive_session(op.name(), op.label(), "lamynus".to_owned(), true, false)
    }

    pub(super) fn start_interactive_session(&mut self, code: &str, label: &str, owner: String, mesh_data: bool, brep_data: bool) -> Result<()> {
        self.cancel();
        if code == "BuilderOutsideRingRail" {self.outside_rail_shape=None;}
        self.addon_session = Some(AddonSession {
            profile_edit: None,
            reverse_boolean: false,
            extract_edges: if code == super::tspline_edges::OFFSET && owner == "lamynus" { Some(std::sync::Arc::new(super::tspline_edges::ExtractEdges::capture(self)?)) } else { None },
            prompt_session: uuid::Uuid::new_v4(),
            prompt_revision: 0,
            drawing_modifiers: (false, false),
            surface_grip: None,
            code: code.to_owned(),
            label: label.to_owned(),
            typed: self.addon_typed.get(code).cloned(),
            owner,
            reply: Reply::default(),
            lines: Vec::new(),
            hover_lines: Vec::new(),
            curve_hover_handles: None,
            tris: Vec::new(),
            rubber_from: None,
            last_point: None,
            selection_seen: self.selection_revision,
            sub_seen: self.sub_revision(),
            hover_at: None,
            mesh_data,
            brep_data,
            seen: Default::default(),
            boolean_sources: Default::default(),
            boolean_preview_sources: Default::default(),
            boolean_definitions: Default::default(),
            boolean_preview_definitions: Default::default(),
            boolean_source_tolerance: None,
            boolean_preview_tolerance: None,
            pick: None,
        });
        self.events.emit(
            crate::command_events::EventKind::Started,
            code,
            "interactive",
            None,
        );
        if let Err(e) = self.session_step(Input::Start) {
            self.addon_session = None;
            return Err(e);
        }
        Ok(())
    }

    /// Send one input; adopt the reply (or, for `hover`, only its preview).
    pub(super) fn session_step(&mut self, input: Input) -> Result<()> {
        self.session_step_with_drag(input, None)
    }

    pub(crate) fn picking_duplicate_edges(&self) -> bool {
        self.dupedge_needs_pick() || self.addon_session.as_ref().is_some_and(|session|
            session.code == lamynus_curve_tools::DUP_EDGE && session.reply.want == Want::Objects)
    }

    pub(super) fn session_step_with_drag(&mut self, input: Input, drag: Option<[f64; 3]>) -> Result<()> {
        // An unpicked BRep must not fall back to chaining all display mesh edges.
        if matches!(input, Input::Enter) && self.picking_duplicate_edges()
            && !self.subselection().iter().any(|item| matches!(item.subset, lamynus_scene::scene::Subelement::BrepEdge(_)))
            && self.selected().iter().any(|id| self.document().entities.get(id)
                .is_some_and(|e| matches!(e.geometry, Geometry::Brep(_))))
        {
            return Err(Error::Missing("BRep edge selection"));
        }
        if matches!(input, Input::Enter) && self.addon_session.as_ref()
            .is_some_and(|s| s.owner == "lamynus" && s.code == "gvJoinHistory") {
            let session = self.addon_session.take();
            let result = self.create_join_history();
            if result.is_err() { self.addon_session = session; }
            return result;
        }
        if self.boolean_builder_worker_pending() { return Err(Error::Busy); }
        if matches!(input, Input::Enter) && self.request_ring_rail_confirmation()? { return Ok(()); }
        if matches!(input, Input::Enter) && let Some(code)=self.addon_session.as_ref()
            .filter(|s|s.reply.want==Want::Objects && matches!(s.owner.as_str(),"lamynus_matrix"|"lamynus_settings"|"lamynus_setting_tools"))
            .map(|s|s.code.clone())
            && self.start_settings_with_handles(&code)? { return Ok(()); }
        let Some(session) = self.addon_session.as_ref() else {
            return Err(Error::Missing("interactive command"));
        };
        if session.boolean_sources.values().any(|stamp| self.document().resolve(stamp).is_err())
            || !self.boolean_definitions_current(&session.boolean_definitions)
            || session.boolean_source_tolerance.is_some_and(|t| !self.document().effective_tolerance().is_ok_and(|current| current.absolute_mm == t)) {
            if let Some(session) = self.addon_session.as_mut() {
                session.lines.clear();
                session.hover_lines.clear();
            }
            return Err(Error::Stale("Boolean Builder source; restart command"));
        }
        let mesh_op = super::mesh_boolean::MeshBoolean::from_name(&session.code);
        let extrude_lines = matches!(session.code.as_str(),super::extrude_lines::CODE | super::extrude_lines::tapered::CODE) && session.owner == "lamynus";
        let extrude_point = session.code == super::extrude_point::CODE && session.owner == "lamynus";
        let from_lines = session.code == super::from_lines::CODE && session.owner == "lamynus";
        let split_curves = session.code == super::split_curves::CODE && session.owner=="lamynus";
        let reduce = session.code == "ReduceMesh";
        let outline = session.code == "MeshOutline";
        let ts_plane = session.code == "tsPlane" && session.owner == "lamynus";
        let pick_edges = self.collecting_cage_edges();
        if pick_edges && matches!(&input,Input::Option{name,..} if name=="Offset") {
            if self.tspline_component_kind()!=Some(lamynus_scene::scene::PickKind::Edge) { return Err(Error::Invalid("Select T-Spline edges")); }
            return self.extract_cage_edges(true);
        }
        let extract_edges = session.extract_edges.clone();
        let ts_pivot = session.code == "tsManipSetPivot" && session.owner == "lamynus";
        let gumball_axis = session.code == super::tspline_manipulator::GUMBALL_AXIS && session.owner == "lamynus";
        let ts_axis = super::tspline_manipulator::numeric_axis(&session.code).filter(|_| session.owner == "lamynus");
        let mesh_groups = mesh_op.is_some_and(|op| op != super::mesh_boolean::MeshBoolean::Union);
        let capture_boolean_sources = (session.code == "BuilderBooleanBuilder" || mesh_groups)
            && session.boolean_sources.is_empty() && matches!(input, Input::Enter);
        let boolean_tolerance = if mesh_op.is_some() || session.code == "BuilderBooleanBuilder" {
            Some(self.document().effective_tolerance()?.absolute_mm)
        } else { None };
        let candidate_sources = if capture_boolean_sources {
            self.selection.iter().map(|id| self.document().stamp(*id).map(|stamp| (*id, stamp)))
                .collect::<Result<Vec<_>>>()?
        } else { Vec::new() };
        let k = self.document().page_unit.factor();
        let hover = matches!(input, Input::Hover { .. });
        let plane = self.input_plane();
        let mut settings: std::collections::BTreeMap<String, Value> = self
            .addon_builder
            .as_ref()
            .filter(|b| b.code == session.code)
            .map(|b| b.values.clone().into_iter().collect::<Vec<_>>())
            .or_else(|| {
                let host = self.addons.as_ref()?.lock().ok()?;
                // Only this command's own parameters (its builder panel).
                Some(host.command_settings(&session.owner, &session.code))
            })
            .unwrap_or_default()
            .into_iter()
            .map(|(key, v)| {
                let json = match v {
                    lamynus_addons::settings::SettingValue::Bool(b) => Value::Bool(b),
                    lamynus_addons::settings::SettingValue::Int(i) => Value::from(i),
                    lamynus_addons::settings::SettingValue::Float(f) => Value::from(f),
                    lamynus_addons::settings::SettingValue::Str(t) => Value::String(t),
                };
                (key, json)
            })
            .collect();
        if let Some(id) = self.addon_builder.as_ref().and_then(|b| b.award_source)
            && !self.document().entities.contains_key(&id)
        {
            return Err(Error::Missing("Award Ring source"));
        }
        if matches!(session.code.as_str(), "BuilderEternity" | "BuilderSignet") {
            let waiting = self.addon_builder.as_ref().is_none_or(|b| !b.preview_started);
            settings.insert("_lamynus_wait_for_start".into(), Value::Bool(waiting));
        }
        if let Some(stage) = self.addon_builder.as_ref().and_then(|b| b.raised_update) {
            settings.insert("_lamynus_rb_update".into(), Value::String(stage.into()));
        }
        // A hovered profile only affects the temporary scene. Enter always uses
        // the last clicked value, even while a profile popup is still open.
        if !matches!(input, Input::Enter)
            && let Some((key, value)) = self.addon_builder.as_ref().and_then(|b| b.profile_preview.as_ref())
        {
            settings.insert(key.clone(), Value::String(value.clone()));
        }
        // This Lamynus stores [`Geo::Cage`] as its own T-Spline cage: an add-on may send cages.
        settings.insert(s::HOST_CAGES.into(), Value::Bool(true));
        if session.code == lamynus_surfaces::EDGE_CURVES {
            // Polycurves travel as samples. Preserve the input distinction
            // needed by EdgeSrf without treating all sampled curves as joined.
            let joined = self.selection.iter().any(|id| {
                matches!(self.document().entities.get(id).map(|e| &e.geometry),
                    Some(Geometry::Curve(Curve::Polycurve { segments, .. })) if segments.len() > 1)
            });
            settings.insert("_surface_joined_input".into(), Value::Bool(joined));
        }
        if session.code == "Builder3dPrinting" && matches!(input, Input::Point { .. } | Input::Hover { .. }) {
            settings.insert("_tools_shift".into(), Value::Bool(session.drawing_modifiers.0));
        }
        if self.drawing_session_id().is_some() {
            if session.code == lamynus_curve_tools::BLEND_ADJ
                && let Some((index, click)) = session.surface_grip
            {
                settings.insert("_curve_grip".into(), Value::from(index));
                settings.insert("_curve_click".into(), Value::Bool(click));
            }
            if crate::surface_menu::is_command(&session.code) {
                settings.insert("_surface_interactive".into(), Value::Bool(true));
                if let Some((index, click)) = session.surface_grip {
                    settings.insert("_surface_grip".into(), Value::from(index));
                    settings.insert("_surface_click".into(), Value::Bool(click));
                }
            }
            settings.insert("_curve_interactive".into(), Value::Bool(true));
            if matches!(input, Input::Point { .. } | Input::Hover { .. } | Input::Selection) {
                settings.insert("_curve_shift".into(), Value::Bool(session.drawing_modifiers.0));
                settings.insert("_curve_alt".into(), Value::Bool(session.drawing_modifiers.1));
            }
        }
        if let Some(delta) = drag {
            if session.code != "TSClayExtrude" || !delta.iter().all(|x| x.is_finite()) {
                return Err(Error::Invalid("cage extrusion vector"));
            }
            settings.insert(s::CAGE_DRAG_MM.into(), serde_json::json!(mm(delta, k)));
        }
        if mesh_op.is_some() || session.code == "BuilderBooleanBuilder" {
            settings.insert("_lamynus_document_tolerance_mm".into(), Value::from(boolean_tolerance.expect("Boolean tolerance")));
        }
        if matches!(session.code.as_str(), "BuilderRingRail" | "TopIconRingRail")
            && matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_tools" | "lamynus_top11")
            && let Some(shape) = &self.ring_rail_shape {
                settings.insert("_lamynus_ring_rail_shape".into(), serde_json::to_value(shape).map_err(|_| Error::Invalid("custom Ring Rail shape"))?);
            }
        if session.code == "BuilderBooleanBuilder" && self.selection.len() > MAX_SELECTION {
            return Err(Error::Budget("Boolean selection"));
        }
        let current: Vec<_> = self.selection.iter().copied().collect();
        let preview_definitions = if session.code == "BuilderBooleanBuilder" || (mesh_groups && capture_boolean_sources) {
            Some(self.boolean_selection_definitions()?)
        } else { None };
        let accepted_definitions = if capture_boolean_sources { preview_definitions.clone() } else { None };
        let preview_sources = if session.code == "BuilderBooleanBuilder" {
            Some(current.iter().map(|id| self.document().stamp(*id).map(|stamp| (*id, stamp)))
                .collect::<Result<std::collections::BTreeMap<_, _>>>()?)
        } else { None };
        if let Some(s) = self.addon_session.as_mut() {
            s.seen.extend(current);
            if let Some(stamps) = preview_sources { s.boolean_preview_sources = stamps; }
            if let Some(definitions) = preview_definitions { s.boolean_preview_definitions = definitions; }
            s.boolean_preview_tolerance = boolean_tolerance;
        }
        let Some(session) = self.addon_session.as_ref() else {
            return Err(Error::Missing("interactive command"));
        };
        let worker_roots: Vec<_> = if self.background_boolean_builder && matches!(input, Input::Enter | Input::Selection)
            && matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_boolean_builder")
            && session.code == "BuilderBooleanBuilder"
            && session.reply.state.get("objects").and_then(Value::as_array).is_some_and(|objects| !objects.is_empty()) {
                let visible: std::collections::BTreeSet<_> = self.scene.as_ref().into_iter().flat_map(|scene| &scene.objects)
                    .filter(|object| self.selection.contains(&object.root))
                    .map(|object| object.root).collect();
                self.selected_ordered().into_iter().filter(|id| visible.contains(id)).collect()
            } else { Vec::new() };
        let worker = session.reply.state.get("objects").and_then(Value::as_array).is_some_and(|objects|
            worker_roots.iter().any(|id| !objects.iter().any(|object| object.get(0).and_then(Value::as_str) == Some(id.to_string().as_str()))));
        let selection = if mesh_op.is_some() && matches!(input, Input::Enter) {
            self.selected_ordered().into_iter().map(|id| Selected { id: id.to_string(), ..Default::default() }).collect()
        } else if worker || mesh_op.is_some() || reduce || extrude_point || extrude_lines || from_lines || split_curves || outline || ts_plane || ts_pivot || gumball_axis || extract_edges.is_some() || pick_edges || ts_axis.is_some() {
            Vec::new()
        } else {
            self.session_selection(k, session)?
        };
        let mut event = Event {
            command: session.code.clone(),
            input,
            state: session.reply.state.clone(),
            plane: s::Plane {
                origin: mm(plane.origin, k),
                x: plane.x,
                y: plane.y,
            },
            selection,
            pick: session.pick.map(|p| mm(p, k)),
            settings,
        };
        if session.code == lamynus_surfaces::SHRINK {
            let limits = lamynus_core::budget::Limits::default();
            let mut windows = serde_json::Map::new();
            for target in &event.selection {
                let Ok(id) = uuid::Uuid::parse_str(&target.id) else { continue };
                let Some(entity) = self.document().entities.get(&lamynus_core::identity::ObjectId(id)) else { continue };
                if let Some(trim) = lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits)? {
                    windows.insert(target.id.clone(), serde_json::json!(shrink_window(&trim)));
                }
            }
            event.settings.insert("_shrink_windows".into(), Value::Object(windows));
        }
        let reverse_ready = session.reverse_boolean && !session.boolean_sources.is_empty();
        if reverse_ready {
            event.settings.insert("_lamynus_reverse_boolean".into(), Value::Bool(true));
            event.settings.insert("bb_mode".into(), Value::from("difference"));
        }
        let profile_edit = session.profile_edit.clone();
        if let Some(edit) = &profile_edit {
            event.settings.insert("pp_mode".into(), Value::String("free_place".into()));
            event.settings.insert("pp_mirror".into(), Value::Bool(edit.partner.is_some() && edit.detached.is_none()));
            event.settings.insert("pp_added_stations".into(), Value::String(edit.detached.clone().unwrap_or_default()));
        }
        let outside = event.command == "BuilderOutsideRingRail" && matches!(session.owner.as_str(),"lamynus_matrix"|"lamynus_tools");
        let outside_source = if outside {self.outside_source(&event.selection)} else {None};
        if outside {
            if let Some(id) = outside_source {
                let entity = &self.document().entities[&id];
                let Geometry::Curve(source)=&entity.geometry else {return Err(Error::Invalid("outside source"));};
                let world = lamynus_core::top11::bake_curve(source,entity.placement)?;
                let scale=Transform([[k,0.,0.,0.],[0.,k,0.,0.],[0.,0.,k,0.],[0.,0.,0.,1.]]);
                let source=lamynus_core::top11::bake_curve(&world,scale)?;
                event.settings.insert("_lamynus_outside_source".into(),serde_json::to_value(source).map_err(|_| Error::Invalid("outside source"))?);
            }
            if let Some(profile)=&self.outside_rail_shape {
                event.settings.insert("_lamynus_outside_profile".into(),serde_json::to_value(profile).map_err(|_| Error::Invalid("outside profile"))?);
            }
        }
        if matches!(event.command.as_str(), "TSClayBezel" | "ClayooCreationClayooBezel")
            && matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_setting_tools")
            && let Some(builder) = self.addon_builder.as_mut()
        {
            builder.size_clay_bezel(&mut event);
        }
        if worker {
                let preview = matches!(event.input, Input::Selection);
                return self.request_boolean_builder_worker(event, preview, Some(worker_roots), k);
            }
        let center_edges = if pick_edges && event.input==Input::Enter { Some(super::tspline_edges::ExtractEdges::capture(self)?) } else { None };
        let history_pick = session.owner == "lamynus" && super::surface_edit::handles_history(&event.command);
        let reply: Reply = if reverse_ready {
            let preview = !matches!(event.input, Input::Enter);
            if self.selection.iter().all(|id| session.boolean_sources.contains_key(id)) {
                let prompt = "Boolean Difference: select objects to cut, Enter";
                let reply = Reply::ask(prompt, event.state.clone()).want(Want::Objects);
                if preview { reply } else { reply.refuse(prompt) }
            } else {
                let reply = super::boolean_builder_worker::calculate(&event, &Default::default(), preview, None)?;
                if preview { return self.accept_boolean_worker_preview(reply); }
                reply
            }
        } else if history_pick {
            let need = if event.command == super::surface_edit::SWEEP2_HISTORY { 2 } else { 1 };
            let n = self.selected_ordered().len();
            let prompt = if n < need {
                if n == 0 { "Select first rail" } else { "Select second rail" }
            } else { "Select cross section curves. Press Enter when done" };
            if matches!(event.input, Input::Enter) && n > need {
                self.dispatch_sweep_history(&event.command)?;
                self.invoked_feature = Some(event.command.clone());
                self.addon_session = None;
                return Ok(());
            }
            let r = Reply::ask(prompt, Value::Null).want(Want::Objects);
            if matches!(event.input, Input::Enter) { r.refuse(prompt) } else { r }
        } else if pick_edges {
            Reply { prompt:"Select T-Spline edges, Enter to extract".into(),want:Want::Objects,
                options:vec![s::OptionToken::action("Offset")],done:center_edges.is_some(),..Default::default() }
        } else if let Some(extract) = &extract_edges {
            extract.step(self, &event)?
        } else if let Some(axis) = ts_axis {
            self.cage_number_step(axis, &event)?
        } else if ts_pivot {
            self.cage_pivot_step(&event)?
        } else if gumball_axis {
            self.gumball_axis_step(&event, k)?
        } else if ts_plane {
            super::tspline_faces::plane_step(&event, self.coordinator.limits())?
        } else if outline {
            self.mesh_outline_step(&event.input)?
        } else if extrude_point {
            self.extrude_point_step(&event)?
        } else if extrude_lines {
            self.extrude_lines_step(&event)?
        } else if from_lines {
            self.from_lines_step(&event.input)?
        } else if split_curves {
            self.split_curves_step(&event.input)?
        } else if reduce {
            self.reduce_mesh_step(&event.input)?
        } else if let Some(op) = mesh_op {
            match op.step(&mut event)? {
                Some(reply) => reply,
                None if self.background_boolean_builder => {
                    // Union has one selection stage and therefore no earlier accepted-source stamp.
                    if let Some(session) = self.addon_session.as_mut() {
                        session.boolean_source_tolerance = boolean_tolerance;
                    }
                    return self.request_boolean_builder_worker(event, false, None, k);
                }
                None => super::mesh_boolean::Operands::read(&event)?.compute(
                    self.document(), event.clone(), self.coordinator.limits(), &Default::default())?,
            }
        } else if session.owner == "lamynus" && session.code == "gvJoinHistory" {
            Reply::ask("Join History: select curves, Enter to join", serde_json::json!({})).want(Want::Objects)
        } else if session.owner == "lamynus" && self.drawing_session_id().is_some() {
            use s::Interactive;
            if lamynus_curves::Curves::SESSION_COMMANDS.contains(&event.command.as_str()) {
                lamynus_curves::Curves::step(&event)
            } else if crate::surface_menu::is_command(&event.command) {
                lamynus_surfaces::Surfaces::step(&event)
            } else {
                lamynus_curve_tools::CurveTools::step(&event)
            }.map_err(Error::Io)?
        } else {
            let bytes = serde_json::to_vec(&event).map_err(|e| Error::Io(e.to_string()))?;
            let host = self
                .addons
                .clone()
                .ok_or(Error::Unsupported("add-on host"))?;
            let answer = host
                .lock()
                .map_err(|_| Error::Io("add-on host poisoned".into()))?
                .session(&event.command, &bytes);
            match answer {
                Ok(bytes) => serde_json::from_slice(&bytes)
                    .map_err(|e| Error::Io(format!("{}: trả lời không hợp lệ: {e}", event.command)))?,
                Err(e) => {
                    if !hover {
                        self.cancel_addon_session();
                    }
                    return Err(Error::Io(e));
                }
            }
        };
        if event.settings.contains_key("_lamynus_ring_rail_shape") && reply.error.is_none()
            && reply.state.get("_lamynus_ring_rail_curve").is_none() {
                return Err(Error::Unsupported("update the Ring Rail add-on to use custom shapes"));
            }
        if capture_boolean_sources && reply.error.is_none() && !reply.done
            && let Some(objects) = reply.state.get("objects").and_then(Value::as_array)
            && let Some(session) = self.addon_session.as_mut() {
                if let Some(definitions) = accepted_definitions { session.boolean_definitions = definitions; }
                session.boolean_source_tolerance = boolean_tolerance;
                let accepted: std::collections::BTreeSet<_> = objects.iter().filter_map(|entry| entry.get(0)?.as_str()).collect();
                for (id, stamp) in candidate_sources {
                    if accepted.contains(id.to_string().as_str()) {
                        session.boolean_sources.insert(id, stamp);
                    }
                }
            }
        let limits = *self.coordinator.limits();
        if hover {
            let mut lines: Vec<[Point3; 2]> = reply
                .preview
                .iter()
                .flat_map(|g| preview_lines(g, k, &limits))
                .collect();
            lines.extend(self.transformed_selection_lines(&reply, k));
            let rubber = reply.rubber_from.map(|p| doc(p, k));
            if let Some(session) = self.addon_session.as_mut() {
                session.hover_lines = lines;
                session.curve_hover_handles = reply.state.get("_handles").cloned();
                session.rubber_from = rubber.or(session.rubber_from);
                // A command that follows the pointer (Sketch) keeps what the move added.
                if reply.track && reply.error.is_none() && !reply.done {
                    if session.reply.state != reply.state {
                        session.prompt_revision = session.prompt_revision.wrapping_add(1);
                    }
                    session.reply.state = reply.state.clone();
                }
            }
            return Ok(());
        }
        if event.command == "BuilderFourProfile" && reply.error.is_none()
            && let Some(pos) = reply.state["frp_active"].as_f64()
        {
            use lamynus_addons::settings::SettingValue;
            self.set_builder_value("frp_position", SettingValue::Float(pos))?;
            if let [Some(tilt), Some(roll)] = [0, 1].map(|i| reply.state["frp_angles"][i].as_f64()) {
                self.set_builder_value("frp_rotate_z", SettingValue::Float(tilt))?;
                self.set_builder_value("frp_rotate_y", SettingValue::Float(roll))?;
            }
            if let Some(shape) = reply.state["frp_shape"].as_str() {
                self.set_builder_value("frp_shape", SettingValue::Str(shape.to_owned()))?;
            }
        }
        if event.command == "Builder3dPrinting" && reply.error.is_none()
            && (reply.done || self.addon_builder.as_ref().is_some_and(|builder| builder.code == event.command))
            && let Some(dimensions) = reply.state.get("cylinder_dimensions") {
            for (key, field) in [("pr_diameter", "diameter"), ("pr_cylinder_height", "height")] {
                let value = dimensions.get(field).and_then(Value::as_f64).filter(|v| v.is_finite())
                    .ok_or(Error::Invalid("cylinder support dimensions"))?;
                self.set_builder_value(key, lamynus_addons::settings::SettingValue::Float(value))?;
            }
            if reply.done { self.set_builder_value("pr_define_dimensions", lamynus_addons::settings::SettingValue::Bool(false))?; }
        }
        let tr = self.tr.clone();
        self.addon_messages
            .extend(reply.messages.iter().map(|m| tr.text(m)));
        if reply.done {
            let (code, label, seen) = {
                let s = self.addon_session.as_ref().expect("session");
                (s.code.clone(), s.label.clone(), s.seen.clone())
            };
            let canonical_ring = matches!(code.as_str(), "BuilderRingRail" | "TopIconRingRail")
                && self.addon_session.as_ref().is_some_and(|session| matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_tools" | "lamynus_top11"));
            let replacing_ring = canonical_ring && self.ring_rail_replacing();
            let before_revision = self.document().revision;
            let setting_records = self.addon_session.as_ref().is_some_and(AddonSession::uses_setting_gems);
            if !canonical_ring && outside_source.is_none() && profile_edit.is_none() { self.addon_session = None; }
            let recent_revision = self.recent_revision;
            let created = if extrude_point || extrude_lines { reply.state.as_u64().unwrap_or_default() as usize } else if from_lines { 1 } else if split_curves { 0 } else if let Some(extract) = center_edges {
                extract.publish_center(self,false)?
            } else if let Some(extract) = extract_edges {
                extract.finish_offset(self, &reply)?
            } else if ts_axis.is_some() {
                self.commit_cage_number(&reply)?;
                0
            } else if gumball_axis {
                self.commit_gumball_axis(&reply)?;
                0
            } else if ts_pivot {
                let Input::Point { point }=event.input else {return Err(Error::Missing("pivot point"))};
                self.set_cage_pivot(point.map(|v|v/k))?;
                0
            } else if ts_plane {
                self.commit_tspline_plane(&reply)?;
                1
            } else {
                if let Some(edit) = &profile_edit {
                    self.commit_profile_msr(edit, &event, &reply)?
                } else if code=="gvSmartBlend" && self.history_record {
                    self.commit_smart_blend(&event, &reply)?
                } else if self.history_record
                    && matches!(code.as_str(),lamynus_curve_tools::BLEND | lamynus_curve_tools::BLEND_ADJ)
                    && reply.state.get("blend_sources").is_some()
                {
                    self.commit_curve_blend(&code, &reply, &seen)?
                } else if let Some(id)=outside_source {
                    self.commit_outside_rail(id,&event,&reply)?
                } else {
                    self.commit_session_result(&code, &label, &reply, &seen, setting_records,
                        matches!(code.as_str(), "BuilderProfilePlacer" | "BuilderFourProfile").then_some(&event))?
                }
            };
            self.addon_session = None;
            if !reply.sub_select.is_empty() {
                self.apply_addon_sub_select(&reply.sub_select, &seen)?;
            }
            if !self.join_history_worker_pending() {
                self.remember_session(&code, self.recent_revision != recent_revision);
            }
            // The command's panel closes with it, however it was finished (Enter in the
            // command line, right-click, Accept); its values become the next defaults.
            if let Some(b) = self
                .addon_builder
                .take_if(|b| b.interactive && b.code == code)
            {
                if profile_edit.is_none() { self.store_builder_values(&b); }
            }
            if self.join_history_worker_pending() {
                self.events.emit(crate::command_events::EventKind::Progress, &code, "updating History", None);
            } else {
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    &code,
                    &if split_curves { reply.messages.last().cloned().unwrap_or_default() } else if ts_axis.is_some() { "Manipulator applied".into() } else if ts_pivot { "Pivot placed".into() } else if gumball_axis { "Gumball axes set".into() } else if replacing_ring { if before_revision == self.document().revision { "Ring Rail unchanged".into() } else { "Ring Rail replaced".into() } } else { format!("created {created} objects") },
                    Some(crate::command_events::EventOutcome::Committed),
                );
            }
            return Ok(());
        }
        let mut lines: Vec<[Point3; 2]> = reply
            .preview
            .iter()
            .flat_map(|g| preview_lines(g, k, &limits))
            .collect();
        lines.extend(self.transformed_selection_lines(&reply, k));
        let error = reply.error.clone();
        let tris = preview_tris(&reply.preview, k);
        if let Some(session) = self.addon_session.as_mut() {
            session.tris = tris;
            session.prompt_revision = session.prompt_revision.wrapping_add(1);
            session.rubber_from = reply.rubber_from.map(|p| doc(p, k));
            if session.code == "Builder3dPrinting" && reply.state["blend_picks"].is_array() {
                // ChainSupports can change the reference point even without a new click.
                session.last_point = serde_json::from_value::<Point3>(reply.state["tip"].clone()).ok().map(|p|doc(p,k));
                session.hover_at = None;
            } else if matches!(event.input, Input::Undo) && matches!(session.code.as_str(), "Builder3dPrinting" | "BuilderSurfaceInset" | "BuilderFourProfile") {
                // Shift constraints and relative input must follow the restored pick.
                let anchor = if session.code != "Builder3dPrinting" {
                    reply.rubber_from
                } else {
                    let key = if reply.state.get("cylinder_stage").is_some() { "base" } else { "tip" };
                    serde_json::from_value::<Point3>(reply.state[key].clone()).ok()
                };
                session.last_point = anchor.map(|p| doc(p, k));
                session.hover_at = None;
            }
            session.hover_lines.clear();
            session.curve_hover_handles = None;
            if extrude_point || extrude_lines || crate::surface_menu::is_command(&session.code) || crate::curve_menu::by_icon(&session.code).is_some() {
                session.hover_at = None;
            }
            session.lines = lines;
            session.reply = reply;
        }
        match error {
            Some(e) => Err(Error::Io(tr.text(&e))),
            None => Ok(()),
        }
    }

    /// A viewport click while the session waits for a point.
    pub fn session_point(&mut self, point: Point3) -> Result<()> {
        let k = self.document().page_unit.factor();
        let result = self.session_step(Input::Point {
            point: mm(point, k),
        });
        if result.is_ok()
            && let Some(s) = self.addon_session.as_mut()
            && !(s.code == "Builder3dPrinting" && s.reply.state["blend_picks"].is_array())
        {
            s.last_point = Some(point);
        }
        result
    }

    /// The cursor moved over a viewport.
    pub fn session_hover(&mut self, point: Point3) {
        if let Some(s) = self.addon_session.as_mut()
            && matches!(s.reply.want, Want::Point | Want::Number)
            && s.hover_at != Some(point)
        {
            s.hover_at = Some(point);
            let k = self.document().page_unit.factor();
            let _ = self.session_step(Input::Hover {
                point: mm(point, k),
            });
        }
    }

    pub(crate) fn clear_session_hover(&mut self) {
        if let Some(session) = self.addon_session.as_mut() {
            session.hover_at = None;
            session.hover_lines.clear();
        }
    }

    /// The add-on command right-click or an empty Enter would run again.
    pub fn addon_repeatable(&self) -> Option<&str> {
        match self.repeat.as_ref()? {
            super::registry::RepeatCommand::Session(code) => Some(code),
            _ => None,
        }
    }

    /// Run the last add-on command again (right-click or Enter with nothing running).
    pub fn repeat_addon_command(&mut self) -> Result<bool> {
        if self.is_running() || self.addon_session.is_some() {
            return Ok(false);
        }
        let Some(code) = self.addon_repeatable().map(str::to_owned) else {
            return Ok(false);
        };
        if let Some(axis) = super::tspline_manipulator::numeric_axis(&code) {
            self.start_cage_handle_entry(axis)?;
        } else if code == super::tspline_edges::PICK {
            self.start_edge_selection()?;
        } else if code == super::tspline_edges::OFFSET {
            self.extract_cage_edges(true)?;
        } else if code == "tsManipSetPivot" {
            self.start_cage_pivot()?;
        } else if code == super::tspline_manipulator::GUMBALL_AXIS {
            self.start_gumball_axis()?;
        } else if code == "tsPlane" {
            self.start_tspline_plane()?;
        } else if code == super::extrude_point::CODE {
            self.start_extrude_point()?;
        } else if code == super::extrude_lines::tapered::CODE {
            self.start_tapered()?;
        } else if code == super::extrude_lines::CODE {
            self.start_extrude_lines()?;
        } else if code == super::from_lines::CODE {
            self.start_from_lines()?;
        } else if code == super::split_curves::CODE {
            self.start_split_curves()?;
        } else if code == "ReduceMesh" {
            self.start_reduce_mesh()?;
        } else if code == "MeshOutline" {
            self.start_mesh_outline()?;
        } else if let Some(op) = super::mesh_boolean::MeshBoolean::from_name(&code) {
            self.start_mesh_boolean(op)?;
        } else {
            let target = self.session_target(&code).ok_or(Error::Unsupported("command unavailable"))?;
            self.dispatch(&target, super::InvocationOrigin::Cmd)?;
        }
        Ok(true)
    }

    pub(crate) fn menu_collects_objects(&self) -> bool {
        self.transform_pick.is_some() || self.utility_pick.is_some()
    }

    /// An add-on command is waiting for objects: like Rhino's object prompts, every click or
    /// window adds to what was picked before, instead of replacing it (the command reads the
    /// earlier picks from the selection).
    pub fn addon_collects_objects(&self) -> bool {
        if self.menu_collects_objects() { return true; }
        if self.isolated_selection.is_some() { return true; }
        self.addon_session
            .as_ref()
            .is_some_and(|s| matches!(s.reply.want, Want::Objects))
    }

    /// A click in a viewport that may select an object while a session waits for objects:
    /// remember where it landed, so the command knows which part of the curve was picked.
    pub fn note_session_pick(&mut self, point: Option<Point3>) {
        if let Some(s) = self.addon_session.as_mut()
            && matches!(s.reply.want, Want::Objects)
        {
            s.pick = point;
        }
    }

    /// Called every frame: a session waiting for objects hears about selection changes.
    pub fn refresh_addon_session(&mut self) {
        if self.addon_session.as_ref().and_then(|s|s.extract_edges.as_ref()).is_some_and(|edges|!edges.current(self)) {
            self.cancel_addon_session();
            self.addon_messages.push("Extract Edges Offset: source selection changed".into());
            return;
        }
        if self.extrude_point.as_ref().is_some_and(|s| !s.current(self)) {
            self.cancel_addon_session();
            self.addon_messages.push("ExtrudeCrvToPoint: inputs changed".into());
            return;
        }
        if self.extrude_lines.as_ref().is_some_and(|s| !s.current(self)) {
            self.cancel_addon_session();
            self.addon_messages.push("Extrude Lines: inputs changed".into());
            return;
        }
        if self.from_lines.as_ref().is_some_and(|s|!s.current(self)) {
            self.cancel_addon_session();
            self.addon_messages.push("From Lines: inputs changed".into());
            return;
        }
        if self.split_curves.as_ref().is_some_and(|s|!s.current(self)) {
            self.cancel_addon_session();
            self.addon_messages.push("Split Curves: inputs changed".into());
            return;
        }
        if self.reduce_mesh.as_ref().is_some_and(|r| !r.sources_current(self.document())) {
            self.cancel_addon_session();
            self.addon_messages.push("Reduce Mesh: source changed".into());
            return;
        }
        if self.boolean_builder_worker_pending() { return; }
        let Some(s) = self.addon_session.as_ref() else {
            return;
        };
        if s.boolean_sources.values().any(|stamp| self.document().resolve(stamp).is_err())
            || !self.boolean_definitions_current(&s.boolean_definitions)
            || s.boolean_source_tolerance.is_some_and(|t| !self.document().effective_tolerance().is_ok_and(|current| current.absolute_mm == t)) {
            if let Some(s) = self.addon_session.as_mut() {
                s.lines.clear();
                s.hover_lines.clear();
            }
            return;
        }
        let changed_source = s.boolean_preview_sources.values().any(|stamp| self.document().resolve(stamp).is_err())
            || !self.boolean_definitions_current(&s.boolean_preview_definitions)
            || s.boolean_preview_tolerance.is_some_and(|t| !self.document().effective_tolerance().is_ok_and(|current| current.absolute_mm == t));
        let sub = if s.brep_data { self.sub_revision() } else { s.sub_seen };
        if s.selection_seen != self.selection_revision || s.sub_seen != sub || changed_source {
            let rev = self.selection_revision;
            if let Some(s) = self.addon_session.as_mut() {
                s.selection_seen = rev;
                s.sub_seen = sub;
                if s.code == "BuilderBooleanBuilder" {
                    s.lines.clear();
                    s.hover_lines.clear();
                }
            }
            if matches!(self.session_step(Input::Selection), Err(Error::Busy)) && self.boolean_builder_worker_retiring() {
                self.invalidate_boolean_preview();
            }
        }
    }

    /// A line typed at the command line while a session is open. `Ok(false)`: not for the
    /// session (another command name) — the session closed and the caller runs the text.
    pub(super) fn submit_session_text(&mut self, text: &str) -> Result<bool> {
        let Some(session) = self.addon_session.as_ref() else {
            return Ok(false);
        };
        let t = text.trim();
        let expanded = self.tools_input_options().into_iter().find(|o| {
            t.len() == 1 && o.shortcut.is_some_and(|key| t.eq_ignore_ascii_case(&key.to_string()))
        }).map(|o| o.name);
        let t = expanded.as_deref().unwrap_or(t);
        if session.code == "BuilderBooleanBuilder" && t.eq_ignore_ascii_case("UndoBoolean") {
            self.request_undo_boolean()?;
            return Ok(true);
        }
        let accept = match session.code.as_str() {
            "BuilderResize" => "Resize",
            "BuilderCenterLine" => "Start",
            "BuilderMesh" => "Transform",
            "BuilderCustomRail" | "BuilderCustomRailAdvanced" => "Make Rail",
            "BuilderMeshReducer" => "Reduce",
            "BuilderBooleanBuilder" if session.reply.state["objects"].as_array().is_some_and(|v| !v.is_empty()) => "Do Boolean",
            "BuilderBooleanBuilder" => "Set objects",
            _ => "",
        };
        if !accept.is_empty() && t.eq_ignore_ascii_case(accept) {
            self.session_step(Input::Enter)?;
            return Ok(true);
        }
        if session.code == "BuilderProfilePlacer" && self.tr().names(t, "BreakMirror") {
            let entry = session.reply.state["pp_detached"].as_str()
                .ok_or(Error::Invalid("Select a distinct mirrored profile"))?;
            if session.profile_edit.is_some() {
                let entry = entry.to_owned();
                self.set_builder_text("pp_mirror", "false")?;
                let edit = self.addon_session.as_mut().and_then(|s| s.profile_edit.as_mut())
                    .ok_or(Error::Missing("profile edit"))?;
                edit.detached = Some(entry);
                self.refresh_builder_preview();
                return Ok(true);
            }
            let added = match self.addon_builder.as_ref().and_then(|b| b.value("pp_added_stations")) {
                Some(lamynus_addons::settings::SettingValue::Str(v)) if !v.is_empty() => format!("{v};{entry}"),
                _ => entry.to_owned(),
            };
            self.set_builder_text("pp_added_stations", &added)?;
            self.set_builder_value("pp_mirror", lamynus_addons::settings::SettingValue::Bool(false))?;
            self.refresh_builder_preview();
            return Ok(true);
        }
        if session.code == "BuilderProfileEndCap" && s::parse_number(t).is_some() {
            self.set_builder_text("pec_amount", t)?;
            self.refresh_builder_preview();
            return Ok(true);
        }
        if session.code == "BuilderObjectOnCrv" && ["F4", "Down", "Object"].iter().any(|v| t.eq_ignore_ascii_case(v)) {
            self.set_builder_text("ooc_direction", t)?;
            self.refresh_builder_preview();
            return Ok(true);
        }
        if session.code == "BuilderRaised" && (t.eq_ignore_ascii_case("UpdateText") || t.eq_ignore_ascii_case("UpdateRing")) {
            self.update_raised(t.eq_ignore_ascii_case("UpdateText"))?;
            return Ok(true);
        }
        if session.reply.state["awaiting_start"].as_bool() == Some(true)
            && (t.eq_ignore_ascii_case("Start") || t.is_empty())
        {
            self.start_ring_preview()?;
            return Ok(true);
        }
        if t.is_empty() || (t.eq_ignore_ascii_case("Apply")
            && matches!(session.code.as_str(), "BuilderRingRail" | "TopIconRingRail")) {
            self.session_step(Input::Enter)?;
            return Ok(true);
        }
        // A command with a builder panel: its options (`GirdleScale=110`) set panel values.
        if let Some(b) = self
            .addon_builder
            .as_ref()
            .filter(|b| b.code == session.code)
        {
            let (name, value) = match t.split_once('=') {
                Some((n, v)) => (n.trim(), Some(v.trim())),
                None => (t, None),
            };
            if matches!(b.code.as_str(), "TSClayRing" | "TSClaySignetRing")
                && name.eq_ignore_ascii_case("RingSize") {
                // Legacy ClayRing macros use RingSize for a diameter in mm.
                let key = if b.code == "TSClayRing" { "clr_diameter" } else { "cls_diameter" };
                self.set_builder_text(key, value.ok_or(Error::Invalid("ring diameter"))?)?;
                self.refresh_builder_preview();
                return Ok(true);
            }
            if name.eq_ignore_ascii_case("Diameter")
                && matches!(b.code.as_str(), "BuilderRingRail" | "TopIconRingRail")
            {
                let raw = value.ok_or(Error::Invalid("ring rail diameter"))?;
                let raw = raw.trim().to_ascii_lowercase();
                let mm = raw.strip_suffix("mm").unwrap_or(&raw).trim().replace(',', ".")
                    .parse::<f64>().map_err(|_| Error::Invalid("ring rail diameter"))?;
                lamynus_core::ring_size::rail_diameter_mm("diameter", mm)?;
                let prefix = if b.code == "BuilderRingRail" { "rr" } else { "t11" };
                let system = format!("{prefix}_size_system");
                if !matches!(b.value(&system), Some(lamynus_addons::settings::SettingValue::Str(v)) if v == "vnm" || v == "diameter") {
                    self.set_builder_text(&system, "diameter")?;
                }
                self.set_builder_text(&format!("{prefix}_ring_size"), &mm.to_string())?;
                self.refresh_builder_preview();
                return Ok(true);
            }
            // Live prompt options take precedence over same-named builder defaults.
            if let Some(spec) = b.find(name)
                && !((crate::surface_menu::is_command(&session.code) || crate::menu_catalog::TOOLS.contains(&session.code.as_str()))
                    && session.reply.options.iter().any(|o| o.name.eq_ignore_ascii_case(name)
                        || o.name.eq_ignore_ascii_case(&spec.option))) {
                let key = spec.key.clone();
                let steppable = matches!(
                    spec.kind,
                    lamynus_addons::settings::Kind::Bool | lamynus_addons::settings::Kind::Enum { .. }
                );
                match value {
                    Some(v) => self.set_builder_text(&key, v)?,
                    None if steppable => self.step_builder_value(&key)?,
                    None => {
                        let title = super::localize_command_title(&self.tr, &b.code, &b.label);
                        return Err(Error::Io(if self.tr.lang() == lamynus_addons::i18n::Lang::Vi {
                            format!("{title}: gõ {}=giá trị", spec.option)
                        } else {
                            format!("{title}: type {}=value", spec.option)
                        }));
                    }
                }
                self.refresh_builder_preview();
                return Ok(true);
            }
        }
        if session.code == lamynus_curve_tools::ANGLE_ISO && matches!(session.reply.want, Want::Point)
            && matches!(t, "a" | "A" | "d" | "D") {
            self.session_step(Input::Text { text: t.to_ascii_uppercase() })?;
            return Ok(true);
        }
        let (name, value) = match t.split_once('=') {
            Some((n, v)) => (n.trim(), Some(v.trim().to_owned())),
            None => (t, None),
        };
        // The English name always works; in Vietnamese the label works too, with or without
        // accents and spaces (`BothSides`, `Hai phía`, `haiphia`).
        let tr = &self.tr;
        let folded = lamynus_addons::i18n::fold(name);
        let options = &session.reply.options;
        let shortcut = (value.is_none() && self.drawing_session_id().is_some())
            .then(|| super::curve_input::shortcut(session, name)).flatten();
        let exact = options.iter().find(|o| tr.names(name, &o.name) || shortcut == Some(o.name.as_str()));
        let option = exact.or_else(|| {
            let mut hits = options.iter().filter(|o| tr.starts(name, &o.name));
            match (hits.next(), hits.next()) {
                (Some(o), None) if !folded.is_empty() && value.is_some() || folded.len() >= 2 => {
                    Some(o)
                }
                _ => None,
            }
        });
        if let Some(o) = option {
            let name = o.name.clone();
            let value = value.map(|v| tr.english_value(&v));
            if name.eq_ignore_ascii_case("undo") && value.is_none() {
                self.session_step(Input::Undo)?;
            } else {
                self.session_step(Input::Option { name, value })?;
            }
            return Ok(true);
        }
        // Coordinates and numbers belong to the session; another command name closes it.
        let k = self.document().page_unit.factor();
        let plane = self.input_plane();
        let cage_coordinates = session.owner == "lamynus" && matches!(session.code.as_str(), "tsPlane" | "tsManipSetPivot" | super::tspline_manipulator::GUMBALL_AXIS | super::tspline_edges::OFFSET | super::extrude_lines::CODE | super::extrude_lines::tapered::CODE | super::extrude_point::CODE);
        let coordinate_unit = if cage_coordinates { 1.0 } else { k };
        let last = session.last_point.map(|p| mm(p, coordinate_unit));
        let splane = s::Plane {
            origin: mm(plane.origin, coordinate_unit),
            x: plane.x,
            y: plane.y,
        };
        let parsed_point = s::parse_point(t, &splane, last);
        let parsed_number = s::parse_number(t);
        let is_input = parsed_point.is_some() || parsed_number.is_some();
        let is_command =
            !is_input && (Self::resolve_alias(t).is_some() || self.addon_code(t).is_some());
        if is_command {
            // Repeating Smart MSR toggles the existing filter. Canceling first
            // would make command-line dispatch start another session.
            if session.code == "gvSmartMSR" && self.addon_code(t).as_deref() == Some("gvSmartMSR") {
                self.run_addon_command("gvSmartMSR")?;
                return Ok(true);
            }
            self.cancel_addon_session();
            return Ok(false);
        }
        // Radii, influence distances, scale factors and angles can use a
        // reference point. Keep decimal commas ("2,5") numeric. Pass explicit
        // XYZ, relative and world coordinates through the viewport handler.
        let reference_point = matches!(session.reply.want, Want::Number)
            && parsed_number.is_none()
            && matches!(session.code.as_str(),
                lamynus_curves::CIRCLE | lamynus_curves::SPIRAL | lamynus_curves::HELIX
                | "TransformScaleScale1D" | "TransformScaleScale2D" | "TransformScaleScale3D"
                | "TopIconRotate" | "TransformRotate3D" | lamynus_curve_tools::SOFT_EDIT);
        if let Some(p) = parsed_point
            && (matches!(session.reply.want, Want::Point) || reference_point)
        {
            let point = doc(p, coordinate_unit);
            let millimetres = if cage_coordinates { mm(p,k) } else { p };
            self.session_step(Input::Point { point: millimetres })?;
            if let Some(s) = self.addon_session.as_mut()
                && !(s.code == "Builder3dPrinting" && s.reply.state["blend_picks"].is_array()) {
                s.last_point = Some(point);
            }
            return Ok(true);
        }
        self.session_step(Input::Text { text: t.to_owned() })?;
        Ok(true)
    }

    /// Esc: close the session; nothing is created.
    pub fn cancel_addon_session(&mut self) -> bool {
        self.reduce_mesh = None;
        self.split_curves = None;
        self.from_lines = None;
        self.restore_extrude_inputs();
        self.restore_extrude_point_inputs();
        if self.addon_session.as_ref().is_some_and(|session| matches!(session.code.as_str(), "BuilderRingRail" | "TopIconRingRail")) { self.ring_rail_replace = None; }
        self.cancel_boolean_builder_worker();
        match self.addon_session.take() {
            Some(s) => {
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    &s.code,
                    "cancelled",
                    Some(crate::command_events::EventOutcome::Cancelled),
                );
                true
            }
            None => false,
        }
    }

    pub(super) fn session_prompt(&self) -> Option<String> {
        let s = self.addon_session.as_ref()?;
        let p = s.reply.prompt.trim();
        let mut head = if s.profile_edit.as_ref().is_some_and(|edit| edit.partner.is_some()) {
            match (s.reply.preview.len() == 2, s.profile_edit.as_ref().is_some_and(|e| e.detached.is_some()), self.tr.lang() == lamynus_addons::i18n::Lang::Vi) {
                (false, _, true) => "MSR · Di chuyển cặp tiết diện ra khỏi trục đối xứng",
                (false, _, false) => "MSR · Move the pair off the symmetry axis",
                (true, true, true) => "MSR · Enter để tách đối xứng, Esc để hủy",
                (true, true, false) => "MSR · Enter to break the mirror, Esc to cancel",
                (true, false, true) => "MSR · Enter để cập nhật cặp đối xứng, Esc để hủy",
                (true, false, false) => "MSR · Enter to update both mirrored profiles, Esc to cancel",
            }.to_owned()
        } else if s.profile_edit.is_some() && !s.reply.preview.is_empty() {
            if self.tr.lang() == lamynus_addons::i18n::Lang::Vi {
                "MSR · Enter để cập nhật tiết diện đã chọn, Esc để hủy".to_owned()
            } else {
                "MSR · Enter to update the selected profile, Esc to cancel".to_owned()
            }
        } else if p.is_empty() {
            self.tr.command(&s.code, &s.label).to_string()
        } else {
            self.tr.text(p).to_string()
        };
        let tokens = self.drawing_options();
        if !tokens.is_empty() {
            let labels: Vec<_> = tokens.iter().map(|(_, label, _)| label.as_str()).collect();
            head.push_str(&format!(" ( {} )", labels.join(" ")));
        }
        let tools = self.tools_input_options();
        if !tools.is_empty() {
            head.push_str(&format!(" ( {} )", tools.iter().map(|o| o.label.as_str()).collect::<Vec<_>>().join(" ")));
        }
        Some(format!("{head}: "))
    }

    /// Create the geometry and apply the transform of a finished session, in one transaction.
    /// Official Ring Rail add-ons adapt the canonical builder publication, including
    /// its recipe. F6 can therefore edit either entry through the direct owner.
    fn commit_addon_ring_rail(&mut self, code: &str, reply: &Reply) -> Result<usize> {
        use lamynus_core::{builder::{BuilderKind, BuilderSession}, request::Value as Parameter, units::LengthMm};
        use lamynus_addons::settings::SettingValue;
        let custom = self.ring_rail_shape.clone();
        if reply.create.len() != usize::from(custom.is_none()) || !reply.replace.is_empty() || !reply.delete.is_empty()
            || !reply.records.is_empty() || reply.transform.is_some() { return Err(Error::Invalid("Ring Rail reply")); }
        if custom.is_none() && !matches!(&reply.create[0], Geo::Circle { .. }) { return Err(Error::Invalid("Ring Rail circular source")); }
        let (system, size, center) = {
            let builder = self.addon_builder.as_ref().ok_or(Error::Missing("Ring Rail builder"))?;
            let prefix = if code == "TopIconRingRail" { "t11" } else { "rr" };
            let Some(SettingValue::Str(system)) = builder.value(&format!("{prefix}_size_system")) else { return Err(Error::Invalid("Ring Rail size system")) };
            let Some(SettingValue::Float(size)) = builder.value(&format!("{prefix}_ring_size")) else { return Err(Error::Invalid("Ring Rail size")) };
            let coordinate = |name| match builder.value(name) {
                Some(SettingValue::Float(value)) => Ok(*value), None => Ok(0.), _ => Err(Error::Invalid("Ring Rail center")),
            };
            (system.clone(), *size, [coordinate("rr_center_x")?, coordinate("rr_center_y")?, coordinate("rr_center_z")?])
        };
        let diameter = lamynus_core::ring_size::rail_diameter_mm(&system, size)?;
        let standard = match system.as_str() { "us" => "US", "vnm" => "VNM", "diameter" => "explicit", other => other };
        let mut session = BuilderSession::new(BuilderKind::RingRail, self.document(), &[])?;
        session.set_rail_shape(custom.clone(), self.coordinator.limits())?;
        session.set_field("diameter_mm", Parameter::length(LengthMm::try_new(diameter)?))?;
        session.set_field("standard", Parameter::Choice(standard.into()))?;
        session.set_field("us_size", Parameter::ratio(size)?)?;
        for (name, coordinate) in ["center_x_mm", "center_y_mm", "center_z_mm"].into_iter().zip(center) {
            session.set_field(name, Parameter::length(LengthMm::try_new(coordinate)?))?;
        }
        session.refresh(self.document(), &self.builder_registry()?)?;
        if let Some(shape) = custom {
            let curve: Curve = serde_json::from_value(reply.state.get("_lamynus_ring_rail_curve").cloned()
                .ok_or(Error::Missing("custom Ring Rail source"))?).map_err(|_| Error::Invalid("custom Ring Rail source"))?;
            curve.validate(self.coordinator.limits())?;
            if curve != shape.sized_curve(diameter, center, "front", 1., self.coordinator.limits())? {
                return Err(Error::Invalid("custom Ring Rail source mismatch"));
            }
        } else {
            let (geometry, _, _) = to_geometry(&reply.create[0], self.document().page_unit.factor())?;
            if session.preview().is_none_or(|preview| preview.geometry != geometry) { return Err(Error::Invalid("Ring Rail source mismatch")); }
        }
        self.builder = Some(session);
        let result = self.builder_apply();
        if result.is_err() { self.builder = None; }
        result.map(|_| 1)
    }

    fn outside_source(&self, selection: &[Selected]) -> Option<lamynus_core::identity::ObjectId> {
        selection.iter().find_map(|sel| {
            let id = lamynus_core::identity::ObjectId(uuid::Uuid::parse_str(&sel.id).ok()?);
            let e = self.document().entities.get(&id)?;
            (self.ring_rail_tier(e,self.document().page_unit.factor()).is_some()
                || matches!(sel.exact,Some(Geo::Circle{..}))).then_some(id)
        })
    }

    // Only host-resolved inputs may become History dependencies. A third-party
    // reply cannot nominate an arbitrary object or change the publication type.
    fn commit_outside_rail(&mut self, id: lamynus_core::identity::ObjectId, event:&Event, reply:&Reply) -> Result<usize> {
        use lamynus_core::{builder::{BuilderKind,BuilderSession}, request::Value as Parameter, units::LengthMm};
        let [Geo::Nurbs{points,..}]=reply.create.as_slice() else {return Err(Error::Invalid("Outside Ring Rail output"));};
        if !reply.replace.is_empty() || !reply.delete.is_empty() || !reply.records.is_empty() || reply.transform.is_some() {
            return Err(Error::Invalid("Outside Ring Rail reply"));
        }
        let mut session=BuilderSession::new(BuilderKind::OutsideRail,self.document(),&[id])?;
        session.configure_outside()?;
        session.set_field("shape",Parameter::Choice(event.text("orr_shape","smooth").into()))?;
        session.set_field("lock",Parameter::Boolean(event.flag("orr_lock",true)))?;
        for (name,key,default) in [("top_mm","orr_top",3.),("side_mm","orr_side",1.8),("bottom_mm","orr_bottom",1.5)] {
            session.set_field(name,Parameter::length(LengthMm::try_new(event.number(key,default))?))?;
        }
        session.set_rail_shape(self.outside_rail_shape.clone(),self.coordinator.limits())?;
        session.refresh(self.document(), &self.builder_registry()?)?;
        let k=self.document().page_unit.factor();
        if !matches!(session.preview().map(|v|&v.geometry),Some(Geometry::Curve(Curve::Nurbs(n))) if
            n.poles.len()==points.len() && n.poles.iter().zip(points).all(|(a,b)|s::dist(mm(*a,k),*b)<1e-7)) {
            return Err(Error::Invalid("Outside Ring Rail preview mismatch; update Lamynus Jewelry"));
        }
        self.builder=Some(session);
        let result=self.builder_apply();
        if result.is_err() {self.builder=None;}
        result.map(|_|1)
    }

    /// Publish exactly the import that was previewed, under the normal Undo
    /// and scene guards. A different file or document requires a new preview.
    pub fn insert_tool_library_preview(&mut self,item:&crate::object_library::LibraryItem,
        preview:crate::object_library::LibraryPreview)->Result<()> {
        let code=self.addon_builder.as_ref().filter(|b|matches!(b.code.as_str(),
            "BuilderBermarkLibrary"|"BuilderStullerFindingsLibrary")).ok_or(Error::Missing("library builder"))?.code.clone();
        item.check_fresh()?;
        let crate::object_library::LibraryPreview {staged,..}=preview;
        if !staged.is_current(&self.coordinator) || staged.document_id()!=self.document {
            return Err(Error::Stale("library preview"));
        }
        let mut held=self.scene_cache_usage()?;
        held.add(staged.held_usage(),self.coordinator.limits())?;
        self.commit_with_candidate_scene(staged.into_transaction(),held)?;
        self.clear_selection();
        self.addon_session=None;
        self.addon_builder=None;
        self.events.emit(crate::command_events::EventKind::Finished,&code,"library item added",
            Some(crate::command_events::EventOutcome::Committed));
        Ok(())
    }

    pub(super) fn commit_session_result(
        &mut self,
        code: &str,
        label: &str,
        reply: &Reply,
        seen: &std::collections::BTreeSet<lamynus_core::identity::ObjectId>,
        setting_records: bool,
        profile: Option<&Event>,
    ) -> Result<usize> {
        if matches!(code, "BuilderRingRail" | "TopIconRingRail")
            && self.addon_session.as_ref().is_some_and(|session| matches!(session.owner.as_str(), "lamynus_matrix" | "lamynus_tools" | "lamynus_top11")) {
            return self.commit_addon_ring_rail(code, reply);
        }
        let k = self.document().page_unit.factor();
        let layer = self.document().current_layer;
        #[cfg(feature = "occt-brep")]
        NEW_BREPS.with(|c| c.borrow_mut().clear());
        let mut mutations = Vec::new();
        let mut created_ids = Vec::new();
        let mut explicit_layers = std::collections::BTreeSet::new();
        // Bind only surviving source curves. Sweep 4 can then resolve its rails from the profiles.
        let four_rails = if code == "BuilderFourProfile" && reply.delete.is_empty() {
            let event = profile.ok_or(Error::Missing("four rail inputs"))?;
            let ids = event.selection.iter().filter(|s| s.kind == "curve" && s.points.len() >= 2)
                .map(|s| uuid::Uuid::parse_str(&s.id).map(lamynus_core::identity::ObjectId)
                    .map_err(|_| Error::Invalid("four rail id"))).collect::<Result<Vec<_>>>()?;
            Some(<[_; 4]>::try_from(ids).map_err(|_| Error::Invalid("four rail inputs"))?)
        } else { None };
        let profile = profile.filter(|_| code == "BuilderProfilePlacer");
        let pair = (profile.is_some() && reply.state["pp_linked_pair"] == true && reply.create.len() >= 2)
            .then(|| [lamynus_core::identity::ObjectId::new(), lamynus_core::identity::ObjectId::new()]);
        let input_layers = if matches!(code, lamynus_curve_tools::REFIT | lamynus_curve_tools::REBUILD) {
            reply.state.get("input_layer_sources").map(|ids| {
                ids.as_array().filter(|a| a.len() == reply.create.len())
                    .ok_or(Error::Invalid("curve result layer sources"))
            }).transpose()?
        } else {
            None
        };
        for (index, g) in reply.create.iter().enumerate() {
            let (geometry, meta, name) = to_geometry(g, k)?;
            let layer = if let Some(ids) = input_layers {
                let id = ids[index].as_str().and_then(|s| uuid::Uuid::parse_str(s).ok())
                    .map(lamynus_core::identity::ObjectId)
                    .filter(|id| seen.contains(id) || self.selection.contains(id))
                    .ok_or(Error::Invalid("unselected curve layer source"))?;
                self.document().entities.get(&id)
                    .filter(|e| matches!(e.geometry, Geometry::Curve(_)))
                    .ok_or(Error::Stale("curve layer source"))?.attributes.layer
            } else {
                layer_of(g)
                .and_then(|wanted| {
                    self.document()
                        .layers
                        .iter()
                        .find(|(_, l)| l.name.eq_ignore_ascii_case(wanted))
                        .map(|(id, _)| *id)
                })
                .or(layer)
            };
            let mut entity = Entity::new(&name, geometry, layer);
            if let Some(rails) = four_rails && let Geometry::Curve(curve) = &entity.geometry {
                let limits = self.coordinator.limits();
                let points = lamynus_core::surface_kernel::sample_curve(curve, 32, limits)
                    .map_err(|_| Error::Invalid("four rail section"))?;
                let (origin, normal) = super::profile_plane(&points).ok_or(Error::Invalid("four rail plane"))?;
                let chord = points.iter().map(|p| s::sub(*p, origin)).find(|v| s::norm(*v) > 1e-9)
                    .ok_or(Error::Invalid("four rail chord"))?;
                let section = lamynus_core::rhino_semantics::FourRailProfile {
                    rails, origin, normal, x_axis: s::unit(chord),
                };
                lamynus_core::rhino_semantics::set_four_rail_profile(&mut entity, &section, limits)?;
            }
            if let Some(event) = profile
                && let Some(station) = reply.state["pp_stations"].get(created_ids.len()).filter(|v| v.is_object())
            {
                let mirror = pair.filter(|_| created_ids.len() < 2).map(|ids| {
                    entity.id = ids[created_ids.len()];
                    super::profile_msr::Mirror {
                        other: ids[1 - created_ids.len()],
                        rotate: event.flag("pp_mirror_rotate", true),
                    }
                });
                let record = self.profile_record(event, station, entity.id, entity.geometry_revision, mirror)?;
                entity.extensions.insert(lamynus_core::model::PLACED_PROFILE_SLOT.into(), record);
            }
            if matches!(code,"gvSmartTarget"|"gvSmartTargetAdd"|"gvSmartTargetOnCrvEnd") {
                let role=if matches!(g,Geo::Point{..}) {"point"}else{"handle"};
                entity.extensions.insert("lamynus.smart_target".into(),Extension::new(1,serde_json::json!({"role":role}).to_string())?);
            }
            if entity.attributes.layer.is_some() {
                entity.attributes.color = None;
            }
            let mut meta = meta;
            if let Some(placement) = addon_gem_placement(g, k) {
                // A real Lamynus gem: placed in its frame, its record bound to this object.
                entity.placement = placement;
                if let Some(m) = meta.as_mut() {
                    m["gem_id"] = serde_json::to_value(lamynus_core::gem::GemId(entity.id)).unwrap_or_default();
                }
            }
            if let Some(meta) = meta
                && let Ok(x) = Extension::new(1, meta.to_string())
            {
                entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), x);
            }
            if let Some(x) = cage_extension(g) {
                entity.extensions.insert(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT.to_owned(), x);
            }
            created_ids.push(entity.id);
            if layer_of(g).is_some() { explicit_layers.insert(entity.id); }
            mutations.push(Mutation::Insert {
                document: self.document,
                entity,
            });
        }
        let creation_count = mutations.len();
        self.route_gem_inserts(&mut mutations, &explicit_layers)?;
        let added_layer_count = mutations.len() - creation_count;
        let selected = |id: &str| -> Result<lamynus_core::identity::ObjectId> {
            self.selection
                .iter()
                .chain(seen.iter())
                .copied()
                .find(|o| o.to_string() == id)
                .filter(|o| self.document().entities.contains_key(o))
                .ok_or(Error::Invalid("add-on result names an object that is not selected"))
        };
        if let Some(op) = reply.transform.as_ref().filter(|op| !op.per_object.is_empty()) {
            for item in &op.per_object {
                let id = selected(&item.id)?;
                let t = to_transform(&item.matrix, k)?;
                let entity = self
                    .document()
                    .entities
                    .get(&id)
                    .ok_or(Error::Missing("object"))?
                    .clone();
                if op.keep_original {
                    let mut copy =
                        Entity::new(&entity.label, entity.geometry.clone(), entity.attributes.layer);
                    copy.attributes = entity.attributes.clone();
                    copy.extensions = entity.extensions.clone();
                    copy.placement = t.compose(entity.placement)?;
                    if code == "BuilderObjectOnCrv" && let Some(mut record) = lamynus_core::gem::gem_record(&entity) {
                        record.gem_id = lamynus_core::gem::GemId(copy.id);
                        copy.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                    }
                    created_ids.push(copy.id);
                    mutations.push(Mutation::Insert {
                        document: self.document,
                        entity: copy,
                    });
                } else {
                    mutations.push(Mutation::Placement {
                        source: self.document().stamp(id)?,
                        placement: t.compose(entity.placement)?,
                    });
                }
            }
        }
        for r in &reply.replace {
            let id = selected(&r.id)?;
            let entity = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Missing("object"))?;
            // The object keeps its placement: the world geometry goes into its own frame.
            let local = geo_in_local(&r.geo, &entity.placement, k)?;
            let (geometry, _, _) = to_geometry(&local, k)?;
            let source = self.document().stamp(id)?;
            // Trim and extrusion records describe the old geometry: the replacement carries its
            // own shape (a trimmed result is a B-Rep face), so they go (Untrim keeps the
            // surface and drops its trims).
            let stale = [
                lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT,
                lamynus_core::model::EXTRUSION_EXTENSION_SLOT,
            ];
            // A cage stays a T-Spline cage (with the add-on's new crease data); anything else
            // that replaces a cage (its smooth mesh, a NURBS conversion) is no longer one.
            let cage = cage_extension(&r.geo);
            let cage_slot = lamynus_core::model::TSPLINE_BOX_CAGE_SLOT;
            let cage_changes = cage.is_some() || entity.extensions.contains_key(cage_slot);
            let mut extensions = (cage_changes
                || stale.iter().any(|slot| entity.extensions.contains_key(*slot)))
                .then(|| {
                    let mut x = entity.extensions.clone();
                    x.retain(|slot, _| !stale.contains(&slot.as_str()));
                    match cage {
                        Some(c) => {
                            x.insert(cage_slot.to_owned(), c);
                        }
                        None => {
                            x.remove(cage_slot);
                        }
                    }
                    x
                });
            if code == lamynus_surfaces::SHRINK {
                let record = shrink_trim_record(entity, &geometry)?;
                extensions.as_mut().ok_or(Error::Missing("trim extension"))?
                    .insert(lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT.to_owned(), record);
            }
            mutations.push(Mutation::Geometry { source, geometry });
            if let Some(extensions) = extensions {
                mutations.push(Mutation::Extensions { source, extensions });
            }
        }
        for u in &reply.records {
            let id = selected(&u.id)?;
            let entity = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Missing("object"))?;
            let mut extensions = entity.extensions.clone();
            if setting_records && lamynus_core::gem::gem_record(entity).is_some() {
                let styles = u.record.get("styles").filter(|s| s.is_object())
                    .ok_or(Error::Invalid("setting styles"))?;
                extensions.insert(SETTING_STYLES_SLOT.to_owned(), Extension::new(1, styles.to_string())?);
            } else {
                let payload = match lamynus_core::gem::gem_record(entity) {
                    // An Lamynus gem keeps its typed record: only the material (and its colour) an
                    // add-on sets is taken over, never the add-on's own keys.
                    Some(mut record) => {
                        if let Some(material) = u.record.get("material").and_then(Value::as_str) {
                            let color = crate::session::gem::material_color(material).unwrap_or(record.color);
                            let asset = record.asset.clone();
                            record = record.with_material(&asset, material, color);
                        }
                        serde_json::to_string(&record).map_err(|_| Error::Invalid("gem record"))?
                    }
                    None => record_in_local(u.record.clone(), &entity.placement, k)?.to_string(),
                };
                extensions.insert(GEM_EXTENSION_SLOT.to_owned(), Extension::new(1, payload)?);
            }
            mutations.push(Mutation::Extensions {
                source: self.document().stamp(id)?,
                extensions,
            });
        }
        for id in &reply.delete {
            let id = selected(id)?;
            mutations.push(Mutation::Delete {
                source: self.document().stamp(id)?,
            });
        }
        if let Some(op) = reply.transform.as_ref().filter(|op| op.per_object.is_empty()) {
            let transforms: Vec<Transform> = op
                .matrices
                .iter()
                .map(|m| to_transform(m, k))
                .collect::<Result<_>>()?;
            let targets: Vec<_> = self.selection.iter().copied().collect();
            if targets.is_empty() {
                return Err(Error::Missing("selection"));
            }
            for id in &targets {
                let entity = self
                    .document()
                    .entities
                    .get(id)
                    .ok_or(Error::Missing("object"))?
                    .clone();
                if !op.keep_original && transforms.len() == 1 {
                    mutations.push(Mutation::Placement {
                        source: self.document().stamp(*id)?,
                        placement: transforms[0].compose(entity.placement)?,
                    });
                } else {
                    for t in &transforms {
                        let mut copy = Entity::new(
                            &entity.label,
                            entity.geometry.clone(),
                            entity.attributes.layer,
                        );
                        copy.attributes = entity.attributes.clone();
                        copy.extensions = entity.extensions.clone();
                        copy.placement = t.compose(entity.placement)?;
                        created_ids.push(copy.id);
                        mutations.push(Mutation::Insert {
                            document: self.document,
                            entity: copy,
                        });
                    }
                }
            }
        }
        if mutations.is_empty() {
            return Ok(0);
        }
        let scene = self.scene.as_ref().ok_or(Error::Missing("command scene"))?;
        if scene.epoch != self.coordinator.epoch() { return Err(Error::Stale("command scene")); }
        let count = mutations.len() - added_layer_count;
        if code == lamynus_curve_tools::CRV2VIEW_HISTORY && self.history_record
            && reply.state.get("view_sources").is_some()
        {
            mutations.push(self.two_view_recipe(reply, seen, &mutations)?);
        }
        let undo_label = crate::icons::icon_name(code).unwrap_or(label).to_owned();
        if code == "MeshOutline" {
            self.publish_request_with_selection(TransactionRequest::new(&undo_label, mutations), Some(&created_ids))?;
            return Ok(count);
        }
        let touches_history = mutations.iter().any(|mutation| match mutation {
            Mutation::Geometry { source, .. } | Mutation::Placement { source, .. } | Mutation::Delete { source } =>
                self.source_edits_update_join_history(std::slice::from_ref(&source.object)),
            _ => false,
        });
        if touches_history {
            if !self.source_mutations_update_join_history(&mutations) {
                return Err(Error::Unsupported("add-on History edit includes unsupported mutations"));
            }
            let (completion, owner) = self.reserve_addon_history_completion(code)?;
            self.request_join_history_edit_worker(TransactionRequest::new(&undo_label, mutations))?;
            self.mark_addon_history_completion(completion, owner);
            return Ok(count);
        }
        let mut held = self.scene_cache_usage()?;
        // One new object (Line, Circle …): add it to the scene incrementally, as Lamynus's own
        // commands do, instead of rebuilding the scene of the whole document.
        #[cfg(feature = "occt-brep")]
        let mut breps: Vec<lamynus_core::brep::Brep> = NEW_BREPS.with(|c| std::mem::take(&mut *c.borrow_mut()));
        #[cfg(not(feature = "occt-brep"))]
        let breps: Vec<()> = Vec::new();
        if let ([Mutation::Insert { entity, .. }], true) = (mutations.as_slice(), breps.is_empty()) {
            let increment = scene.update_held_usage(Some(entity))?;
            held.add(increment, self.coordinator.limits())?;
            let added = entity.id;
            let prepared = self
                .coordinator
                .prepare_with_held_usage(TransactionRequest::new(&undo_label, mutations), held)?;
            let receipt = self.commit_incremental_scene(prepared, held, increment, Some(added), false)?;
            if receipt.published {
                if code == "BuilderBooleanBuilder" { self.last_builder_boolean = Some(receipt.transaction); }
                self.sync_published(lamynus_core::changes::ChangeCause::Edit);
            }
            if !created_ids.is_empty() {
                self.last_addon_created.insert(code.to_owned(), created_ids);
            }
            return Ok(count);
        }
        #[cfg(feature = "occt-brep")]
        let started = std::time::Instant::now();
        #[allow(unused_mut)]
        let mut prepared = self
            .coordinator
            .prepare_with_held_usage(TransactionRequest::new(&undo_label, mutations), held)?;
        // The kernel's B-Reps bring their display meshes with the transaction.
        #[cfg(feature = "occt-brep")]
        if !breps.is_empty() {
            self.stage_builder_preview_representations(&mut prepared, &mut breps, held)?;
        }
        #[cfg(feature = "occt-brep")]
        lamynus_kernel::editing::profile("add-on commit: transaction + display staged", started);
        let receipt = self.commit_with_candidate_scene(prepared, held)?;
        #[cfg(feature = "occt-brep")]
        lamynus_kernel::editing::profile("add-on commit: + scene and wires", started);
        if receipt.published {
            if code == "BuilderBooleanBuilder" { self.last_builder_boolean = Some(receipt.transaction); }
            self.sync_published(lamynus_core::changes::ChangeCause::Edit);
        }
        #[cfg(feature = "occt-brep")]
        lamynus_kernel::editing::profile("add-on commit: total after bodies", started);
        if !created_ids.is_empty() {
            self.last_addon_created.insert(code.to_owned(), created_ids);
        }
        Ok(count)
    }

    /// Re-selects the live objects most recently created by add-on command `code`.
    pub fn select_last_addon_created(&mut self, code: &str) -> Result<usize> {
        let Some(ids) = self.last_addon_created.get(code) else {
            return Ok(0);
        };
        let live: Vec<_> = ids
            .iter()
            .copied()
            .filter(|id| self.document().entities.contains_key(id))
            .collect();
        if live.is_empty() {
            return Ok(0);
        }
        self.select_objects(&live)?;
        Ok(live.len())
    }

    pub fn has_last_addon_created(&self, code: &str) -> bool {
        self.last_addon_created
            .get(code)
            .is_some_and(|ids| ids.iter().any(|id| self.document().entities.contains_key(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An add-on cage becomes Lamynus's own T-Spline cage: real quad faces (no diagonals), the
    /// box-cage marker with the add-on's creases, and it comes back to the add-on the same.
    #[test]
    fn add_on_cage_is_stored_as_a_tspline_cage_with_its_quads() {
        let cage = Geo::Cage {
            name: String::new(),
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]],
            sharpness: Some(serde_json::json!({"edges": [[1, 2, "inf"]]})),
            smooth: true,
            layer: None,
        };
        let (geometry, meta, name) = to_geometry(&cage, 1.0).unwrap();
        assert!(meta.is_none());
        assert_eq!(name, "SubD");
        let Geometry::Mesh(mesh) = &geometry else { panic!("{geometry:?}") };
        assert_eq!(mesh.faces, vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]], "quads kept");
        let mut entity = Entity::new(&name, geometry, None);
        entity.extensions.insert(lamynus_core::model::TSPLINE_BOX_CAGE_SLOT.into(), cage_extension(&cage).unwrap());
        assert!(lamynus_core::model::is_tspline_box_cage(&entity));
        let back = cage_in_world(&entity, 1.0).unwrap();
        let Geo::Cage { faces, sharpness, smooth, vertices, .. } = &back else { panic!() };
        assert_eq!(faces, &vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]]);
        assert_eq!(vertices.len(), 6);
        assert!(*smooth);
        assert_eq!(sharpness, &Some(serde_json::json!({"edges": [[1, 2, "inf"]]})));
        // The preview is the cage's 7 edges, not 2 × 5 triangle edges.
        assert_eq!(preview_lines(&cage, 1.0, &lamynus_core::budget::Limits::default()).len(), 7);
        // Bad faces are refused.
        let bad = Geo::Cage { name: String::new(), vertices: vec![[0.0; 3]; 3], faces: vec![vec![0, 1, 7]], sharpness: None, smooth: false, layer: None };
        assert!(to_geometry(&bad, 1.0).is_err());
        // A placed (moved) cage comes back in world coordinates and goes into its frame again.
        entity.placement = lamynus_core::geometry::Transform::translation([5.0, 0.0, 0.0]);
        let Some(Geo::Cage { vertices, .. }) = cage_in_world(&entity, 1.0) else { panic!() };
        assert_eq!(vertices[1], [6.0, 0.0, 0.0]);
        let local = geo_in_local(&cage_in_world(&entity, 1.0).unwrap(), &entity.placement, 1.0).unwrap();
        let Geo::Cage { vertices, .. } = local else { panic!() };
        assert!(s::dist(vertices[1], [1.0, 0.0, 0.0]) < 1e-12);
    }

    #[test]
    fn add_on_geometry_converts_to_document_curves() {
        let l = lamynus_core::budget::Limits::default();
        let (g, _, n) = to_geometry(
            &Geo::Polyline {
                points: vec![[0.0; 3], [10.0, 0.0, 0.0], [10.0, 5.0, 0.0]],
                closed: true,
            },
            1.0,
        )
        .unwrap();
        assert_eq!(n, "Polyline");
        let Geometry::Curve(c) = &g else { panic!() };
        c.validate(&l).unwrap();
        let pts = lamynus_core::surface_kernel::sample_curve(c, 5, &l).unwrap();
        assert_eq!(pts[0], pts[4], "closed polyline returns to its start");
        // Document in centimetres: 10 mm → 1 cm.
        let (g, _, _) = to_geometry(
            &Geo::Circle {
                center: [10.0, 0.0, 0.0],
                x: [1.0, 0.0, 0.0],
                y: [0.0, 1.0, 0.0],
                radius: 5.0,
            },
            10.0,
        )
        .unwrap();
        let Geometry::Curve(Curve::Circle { center, radius, .. }) = g else {
            panic!()
        };
        assert_eq!((center, radius), ([1.0, 0.0, 0.0], 0.5));
        let arc = Geo::Arc {
            center: [0.0; 3],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            radius: 2.0,
            angle: std::f64::consts::FRAC_PI_2,
        };
        let (Geometry::Curve(c), _, _) = to_geometry(&arc, 1.0).unwrap() else {
            panic!()
        };
        let pts = lamynus_core::surface_kernel::sample_curve(&c, 3, &l).unwrap();
        assert!(
            (pts[2][0]).abs() < 1e-9 && (pts[2][1] - 2.0).abs() < 1e-9,
            "{pts:?}"
        );
        assert!(
            to_geometry(
                &Geo::Polyline {
                    points: vec![[0.0; 3]],
                    closed: false
                },
                1.0
            )
            .is_err()
        );
        assert!(!preview_lines(&arc, 1.0, &l).is_empty());
    }

    #[test]
    fn add_on_matrices_scale_their_translation_to_document_units() {
        let m = s::translation([10.0, 0.0, 0.0]);
        let t = to_transform(&m, 10.0).unwrap();
        assert_eq!(t.point([0.0; 3]).unwrap(), [1.0, 0.0, 0.0]);
        assert!(
            to_transform(&s::project_to(&s::Plane::default()), 1.0).is_err(),
            "singular"
        );
    }
}

/// Faces above which a smooth cage view takes one subdivision step instead of two.
const CAGE_SMOOTH_TWO_LEVELS: usize = 20_000;

/// The smooth surface Lamynus shades for a T-Spline cage whose payload says `"smooth": true`
/// (Catmull–Clark with the payload's creases); the cage itself stays the wire and the points.
/// Registered with the scene as its [`lamynus_scene::scene::CageSmoothing`].
pub(crate) fn cage_smooth_view(
    mesh: &lamynus_core::geometry::Mesh,
    payload: &str,
) -> Option<(Vec<[f64; 3]>, Vec<([u32; 3], u32)>)> {
    use lamynus_addon_geom::subd::{Poly, sharp};
    let v: serde_json::Value = serde_json::from_str(payload).ok()?;
    if v.get("smooth").and_then(|s| s.as_bool()) != Some(true) || mesh.faces.is_empty() {
        return None;
    }
    let n = mesh.vertices.len() as u32;
    if mesh.faces.iter().any(|f| f.len() < 3 || f.iter().any(|i| *i >= n)) {
        return None;
    }
    let p = Poly { verts: mesh.vertices.clone(), faces: mesh.faces.clone() };
    let s = v.get("sharpness").map(|j| sharp::sharp_from_json(j, &p)).unwrap_or_default();
    let levels = if mesh.faces.len() > CAGE_SMOOTH_TWO_LEVELS { 1 } else { 2 };
    let fine = if v.get("rhino_subd").and_then(|flag| flag.as_bool()) == Some(true) {
        super::rhino_subd::refine(&p, levels, &s)
    } else {
        sharp::refine(&p, levels, &s).0
    };
    // Children come in parent order: a k-sided face gives k quads, each later step 4 per quad.
    let per = |k: usize| k * 4usize.pow(levels as u32 - 1);
    if fine.faces.len() != mesh.faces.iter().map(|f| per(f.len())).sum::<usize>() {
        return None;
    }
    let mut parent = Vec::with_capacity(fine.faces.len());
    for (face, f) in mesh.faces.iter().enumerate() {
        parent.extend(std::iter::repeat_n(face as u32, per(f.len())));
    }
    let mut tris = Vec::with_capacity(fine.faces.len() * 2);
    for (f, face) in fine.faces.iter().zip(parent) {
        for i in 1..f.len() - 1 {
            tris.push(([f[0] + n, f[i] + n, f[i + 1] + n], face));
        }
    }
    Some((fine.verts, tris))
}
