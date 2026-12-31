// SPDX-License-Identifier: LGPL-2.1-or-later
//! Pavé, azure, prong, sphere and springs sessions (`LAMYNUS-L2-04-12`).
//!
//! Each builder is one session: `open` validates the selection, `recompute` rebuilds the pure plan
//! from the typed parameters, and `apply` commits the whole plan in one transaction. Cancel only
//! drops the session, so no preview stone or marker ever leaks into the document.

use crate::session::Controller;
use lamynus_core::{
    Error, Result,
    budget::Limits,
    gem::{GemId, GemInstance, GemMesh, GemRecord, GemSpec, build_mesh, gem_record_in},
    gem_pave::{
        AzureParams, AzurePlan, PaveCorrection, PaveFeature, PaveGemFrame, PaveLayout, PaveParams, PavePattern,
        PaveStart, PaveStyle, ProngParams, ProngPlan, SphereParams, SpringParams, marker_axes,
        pave_azures, pave_framework, pave_sphere, pave_surface, refresh_pave_layout,
        spring_relax_with_locks,
    },
    geometry::{Curve, Geometry, NurbsSurface, Point3, Transform},
    identity::{ObjectId, SourceStamp},
    model::{Entity, GEM_EXTENSION_SLOT, GEM_PAVE_EXTENSION_SLOT},
    transaction::Mutation,
};

/// The command family owned by this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum PaveTool {
    Auto,
    Manual,
    Azure,
    Prong,
    Sphere,
    Springs,
}

impl PaveTool {
    pub const ALL: [Self; 6] = [
        Self::Auto,
        Self::Manual,
        Self::Azure,
        Self::Prong,
        Self::Sphere,
        Self::Springs,
    ];
    pub fn command(self) -> &'static str {
        match self {
            Self::Auto => "BuilderPaveDialog",
            Self::Manual => "BuilderPaveBuilder",
            Self::Azure => "BuilderPaveAzureBuilder",
            Self::Prong => "BuilderPaveProngBuilder",
            Self::Sphere => "BuilderPaveSphere",
            Self::Springs => "BuilderGemSprings",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Auto => "Auto Pavé Builder",
            Self::Manual => "Pavé Builder",
            Self::Azure => "Pavé Azure Builder",
            Self::Prong => "Pavé Prong Builder",
            Self::Sphere => "Pavé Sphere",
            Self::Springs => "Gem Springs",
        }
    }
    pub fn uses_surface(self) -> bool {
        matches!(
            self,
            Self::Auto | Self::Manual | Self::Azure | Self::Prong | Self::Springs
        )
    }
    pub fn uses_gems(self) -> bool {
        matches!(self, Self::Azure | Self::Prong | Self::Springs)
    }
    pub fn handles(feature: &str) -> bool {
        Self::ALL.iter().any(|tool| tool.command() == feature)
    }
    pub fn command_name(text: &str) -> Option<&'static str> {
        match text.trim().to_ascii_lowercase().as_str() {
            "gvpavedialog" | "pavedialog" | "autopave" | "autopavebuilder" | "paveauto" => Some(Self::Auto.command()),
            "gvpavebuilder" | "pavebuilder" | "pavemanual" => Some(Self::Manual.command()),
            "gvpaveazurebuilder" | "paveazure" | "paveazurebuilder" | "azure" => Some(Self::Azure.command()),
            "gvpaveprongbuilder" | "paveprong" | "paveprongbuilder" | "paveprongs" => Some(Self::Prong.command()),
            "gvpavesphere" | "pavesphere" => Some(Self::Sphere.command()),
            "gvgemsprings" | "gemsprings" => Some(Self::Springs.command()),
            _ => Self::ALL.into_iter().map(Self::command)
                .find(|feature| feature.eq_ignore_ascii_case(text.trim())),
        }
    }
}

/// The typed parameters of one open builder. Stone stays inline: the session is replaced
/// as a whole on every edit, and boxing would add an allocation to the preview path.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum PaveKind {
    Stone(PaveParams),
    Azure(AzureParams),
    Prong(ProngParams),
    Sphere(SphereParams),
    Spring(SpringParams),
}

impl PaveKind {
    pub fn stone_pattern(&self) -> Option<PavePattern> {
        match self {
            Self::Stone(params) => Some(params.pattern),
            _ => None,
        }
    }
}

/// One gem size & quantity row in the Manual Pavé builder.
#[derive(Debug, Clone, PartialEq)]
pub struct ManualPaveSizeEntry {
    pub size_mm: f64,
    /// `None` fills remaining room with this size; `Some(n)` places `n` stones of this size.
    pub quantity: Option<usize>,
}

/// Snapshot of the interactive Gem Springs stone set for Undo Last and Reset.
#[derive(Debug, Clone)]
struct SpringEditSnapshot {
    gems: Vec<ObjectId>,
    gem_instances: Vec<GemInstance>,
    spring_locked: std::collections::BTreeSet<ObjectId>,
    spring_added: std::collections::BTreeSet<ObjectId>,
    spring_removed: std::collections::BTreeSet<ObjectId>,
    spring_removed_pave_owners: std::collections::BTreeMap<ObjectId, Vec<SourceStamp>>,
    spring_removed_prongs: std::collections::BTreeMap<ObjectId, Vec<SourceStamp>>,
}

/// One live pavé/azure/prong builder.
#[derive(Debug, Clone)]
pub struct GemPaveSession {
    pub tool: PaveTool,
    pub surface: Option<ObjectId>,
    pub surface_geometry: Option<NurbsSurface>,
    surface_entity: Option<Entity>,
    surface_trim: Option<lamynus_core::rhino_semantics::TrimmedSurface>,
    pub surface_stamp: Option<SourceStamp>,
    pub surface_pick: bool,
    pub bottom_surface: Option<ObjectId>,
    bottom_entity: Option<Entity>,
    bottom_trim: Option<lamynus_core::rhino_semantics::TrimmedSurface>,
    bottom_stamp: Option<SourceStamp>,
    pub bottom_pick: bool,
    pub gems: Vec<ObjectId>,
    gem_stamps: Vec<SourceStamp>,
    gem_definitions: Vec<(lamynus_core::identity::DefinitionId, u64)>,
    pub gem_pick: bool,
    pub gem_instances: Vec<GemInstance>,
    pub spring_locked: std::collections::BTreeSet<ObjectId>,
    pub spring_added: std::collections::BTreeSet<ObjectId>,
    pub spring_removed: std::collections::BTreeSet<ObjectId>,
    spring_removed_pave_owners: std::collections::BTreeMap<ObjectId, Vec<SourceStamp>>,
    spring_removed_prongs: std::collections::BTreeMap<ObjectId, Vec<SourceStamp>>,
    spring_initial: Option<SpringEditSnapshot>,
    spring_undo: Vec<SpringEditSnapshot>,
    spring_template: Option<GemInstance>,
    spring_visibility_id: uuid::Uuid,
    pub(crate) spring_prong_preview: Vec<(SourceStamp, Transform, Option<std::sync::Arc<lamynus_core::geometry::Mesh>>)>,
    pub(crate) spring_setting_preview: Vec<(ObjectId, SourceStamp, Transform)>,
    pub kind: PaveKind,
    pub layout: Option<PaveLayout>,
    pub azures: Option<AzurePlan>,
    /// Closed cutter meshes, identical in preview and commit.
    pub azure_bodies: std::sync::Arc<Vec<lamynus_core::geometry::Mesh>>,
    pub prongs: Option<ProngPlan>,
    /// Closed prong bodies in world coordinates, shared by preview and commit.
    pub prong_bodies: std::sync::Arc<Vec<lamynus_core::geometry::Mesh>>,
    pub sphere: Option<Vec<GemInstance>>,
    sphere_host: Option<(Point3, f64)>,
    pub springs: Option<Vec<GemInstance>>,
    pub edit: Option<PaveFeature>,
    pave_refreshed: bool,
    /// Document curve that supplied the attractor, when selected.
    pub attractor_source: Option<ObjectId>,
    /// Document curves that supplied the closed region edges, when selected.
    pub edge_sources: Vec<ObjectId>,
    /// Stations whose stored UV left the surface domain after a refresh.
    pub conflicts: Vec<GemId>,
    /// Manual Pavé exact quantity; `None` fills the region.
    pub quantity: Option<usize>,
    /// Multi-size stone list for Manual Pavé (diameter mm + optional per-size count).
    pub manual_sizes: Vec<ManualPaveSizeEntry>,
    /// True while waiting for the user to click a start point on the pavé surface.
    pub start_point_pick: bool,
    /// Auto Pavé stages the centre until a second click accepts the direction.
    pub(crate) direction_origin: Option<[f64; 2]>,
    pub(crate) start_inputs: Option<(PaveStart, Vec<SourceStamp>)>,
    guide_stamps: Vec<SourceStamp>,
    /// Name shown in the style browser; edits are local to the window.
    pub style_name: String,
    pub preview: lamynus_core::gem_pave::PavePreview,
    pub brep: bool,
    preview_meshes: std::sync::OnceLock<Vec<(std::sync::Arc<GemMesh>, Transform)>>,
}

const PAVE_FRAME_SLOT: &str = lamynus_core::model::GEM_PAVE_FRAME_SLOT;

pub(crate) fn pave_direction_angle(origin: [f64; 2], uv: [f64; 2]) -> Result<f64> {
    let (du, dv) = (uv[0] - origin[0], uv[1] - origin[1]);
    if du == 0. && dv == 0. { return Err(Error::Invalid("pick a distinct pavé direction point")); }
    Ok(dv.atan2(du).to_degrees())
}

fn surface_domain_center(surface: &NurbsSurface) -> [f64; 2] {
    surface.domain.map(|domain| domain[0] + (domain[1] - domain[0]) * 0.5)
}

pub(super) fn relative_to_rigid_frame(base: Transform, pose: Transform) -> Result<Transform> {
    let mut inverse = Transform::identity();
    for i in 0..3 {
        for j in 0..3 { inverse.0[i][j] = base.0[j][i]; }
        inverse.0[i][3] = -(0..3).map(|j| inverse.0[i][j] * base.0[j][3]).sum::<f64>();
    }
    inverse.compose(pose)
}

fn orient_pave_station(station: &mut lamynus_core::gem_pave::PaveStation, reversed: bool) {
    if reversed {
        station.normal = station.normal.map(|component| -component);
        for row in &mut station.transform.0[..3] {
            row[1] = -row[1];
            row[2] = -row[2];
        }
    }
}

pub(super) use lamynus_core::gem_pave::pave_footprint_inside;
use lamynus_core::gem_pave::{pave_rectangular_seams, pave_segments_touch};

fn pave_trim_center_inside(surface: &NurbsSurface, trim: &lamynus_core::rhino_semantics::TrimmedSurface,
    uv: [f64; 2], limits: &Limits) -> Result<bool> {
    if lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? == Some(true) { return Ok(true); }
    let seams = pave_rectangular_seams(surface, trim, limits);
    if !(0..2).any(|axis| seams[axis] && (uv[axis] == surface.domain[axis][0] || uv[axis] == surface.domain[axis][1]))
        || (0..2).any(|axis| !seams[axis] && (uv[axis] <= surface.domain[axis][0] || uv[axis] >= surface.domain[axis][1])) {
        return Ok(false);
    }
    for hole in &trim.inners {
        for du in if seams[0] { -1..=1 } else { 0..=0 } {
            for dv in if seams[1] { -1..=1 } else { 0..=0 } {
                let point = [uv[0]+du as f64*(surface.domain[0][1]-surface.domain[0][0]),
                             uv[1]+dv as f64*(surface.domain[1][1]-surface.domain[1][0])];
                if lamynus_core::rhino_semantics::classify_trim_loop_uv(hole, point)? != Some(false) { return Ok(false); }
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod trim_footprint_tests {
    use super::*;

    #[test]
    fn affine_girdle_detects_outer_edge_and_holes_even_when_center_is_inside() {
        let limits = Limits::default();
        let surface = lamynus_core::surface_kernel::plane([0.,0.,0.], [1.,0.,0.], [0.,1.,0.], 20., 20., &limits).unwrap();
        let mut trim = lamynus_core::rhino_semantics::TrimmedSurface { underlying: surface.clone(),
            outer: vec![[0.1,0.1], [0.9,0.1], [0.9,0.9], [0.1,0.9]],
            inners: vec![vec![[0.4,0.4], [0.6,0.4], [0.6,0.6], [0.4,0.6]]], reversed: false };
        let station = |uv: [f64; 2]| {
            let point = [uv[0] * 20., uv[1] * 20., 0.];
            lamynus_core::gem_pave::PaveStation { index: 0, uv, point, normal: [0.,0.,1.],
                tangent: [1.,0.,0.], spec: GemSpec::round(2., 1.3).unwrap(),
                transform: Transform::translation(point), gem: None }
        };
        for uv in [[0.12,0.5], [0.355,0.5]] {
            assert_eq!(lamynus_core::rhino_semantics::classify_trim_uv(&trim, uv).unwrap(), Some(true));
            assert!(!pave_footprint_inside(&surface, &trim, &station(uv), &limits).unwrap());
        }
        assert!(pave_footprint_inside(&surface, &trim, &station([0.25,0.25]), &limits).unwrap());
        trim.inners = vec![vec![[0.49,0.49], [0.51,0.49], [0.51,0.51], [0.49,0.51]]];
        assert_eq!(lamynus_core::rhino_semantics::classify_trim_uv(&trim, [0.48,0.5]).unwrap(), Some(true));
        assert!(!pave_footprint_inside(&surface, &trim, &station([0.48,0.5]), &limits).unwrap());
    }

    #[test]
    fn affine_girdle_check_follows_a_translated_vertical_reversed_surface() {
        let limits = Limits::default();
        let surface = lamynus_core::surface_kernel::plane([100.,-25.,7.], [0.,1.,0.], [0.,0.,1.], 20., 20., &limits).unwrap();
        let trim = lamynus_core::rhino_semantics::TrimmedSurface { underlying: surface.clone(),
            outer: vec![[0.1,0.1], [0.9,0.1], [0.9,0.9], [0.1,0.9]],
            inners: vec![vec![[0.4,0.4], [0.6,0.4], [0.6,0.6], [0.4,0.6]]], reversed: true };
        let station = |uv: [f64; 2]| {
            let point = [100., -25. + uv[0] * 20., 7. + uv[1] * 20.];
            lamynus_core::gem_pave::PaveStation { index: 0, uv, point, normal: [-1.,0.,0.],
                tangent: [0.,1.,0.], spec: GemSpec::round(2., 1.3).unwrap(),
                transform: Transform([[0.,0.,-1.,point[0]], [1.,0.,0.,point[1]],
                    [0.,-1.,0.,point[2]], [0.,0.,0.,1.]]), gem: None }
        };
        assert!(!pave_footprint_inside(&surface, &trim, &station([0.355,0.5]), &limits).unwrap());
        assert!(pave_footprint_inside(&surface, &trim, &station([0.25,0.25]), &limits).unwrap());
    }
}

// Use the source surface, never its viewport triangulation. A complete sphere has
// a closed equator, antipodal samples and a single radius at every latitude.
fn pave_sphere_source(controller: &Controller, id: ObjectId) -> Result<(Point3, f64)> {
    let document = controller.document();
    let entity = document.entities.get(&id).ok_or(Error::Stale("pavé sphere"))?;
    let limits = controller.coordinator.limits();
    let tolerance = document.effective_tolerance()?.absolute_mm;
    let invalid = Error::Invalid("select a complete spherical surface");
    #[cfg(feature = "occt-brep")]
    let _permit = if matches!(entity.geometry, Geometry::Brep(_)) {
        Some(controller.coordinator.external_memory_account().try_acquire_surface_snap()?)
    } else { None };
    if matches!(entity.geometry, Geometry::Surface(_))
        && lamynus_core::rhino_semantics::trimmed_surface_of(entity, limits)?.is_some() {
        return Err(invalid);
    }
    let sample = |u: f64, v: f64| -> Result<Point3> {
        match &entity.geometry {
            Geometry::Surface(s) => {
                let [u, v] = std::array::from_fn(|i| s.domain[i][0] + [u, v][i] * (s.domain[i][1] - s.domain[i][0]));
                entity.placement.point(lamynus_core::surface_kernel::evaluate(s, u, v, limits)?)
            }
            #[cfg(feature = "occt-brep")]
            Geometry::Brep(brep) if brep.topology().faces.len() == 1 => {
                let uv = [u * std::f64::consts::TAU, (v - 0.5) * std::f64::consts::PI];
                let frame = lamynus_kernel::measurement::try_brep_face_uv_frame(
                    brep, brep.topology().faces[0], entity.placement, uv, tolerance, limits)
                    .map_err(|e| Error::Io(format!("pavé sphere source: {e}")))?
                    .ok_or(Error::Invalid("incomplete spherical surface"))?;
                Ok(frame.point)
            }
            _ => Err(Error::Invalid("expected spherical surface")),
        }
    };
    let a = sample(0.125, 0.5)?;
    let b = sample(0.625, 0.5)?;
    let center = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
    let distance = |a: Point3, b: Point3| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
    let radius = distance(a, center);
    if radius < 0.5 || distance(sample(0., 0.5)?, sample(1., 0.5)?) > tolerance {
        return Err(invalid);
    }
    for u in [0.0625, 0.25, 0.4375, 0.5, 0.75, 0.875] {
        for v in [0.01, 0.25, 0.5, 0.75, 0.99] {
            if (distance(sample(u, v)?, center) - radius).abs() > tolerance { return Err(invalid); }
        }
    }
    if distance(sample(0.125, 0.01)?, sample(0.125, 0.99)?) < radius * 1.99 {
        return Err(invalid);
    }
    Ok((center, radius))
}

fn selected_surface(
    controller: &Controller,
    selection: &[ObjectId],
) -> Result<(ObjectId, NurbsSurface)> {
    let limits = *controller.coordinator.limits();
    for id in selection {
        let entity = controller
            .document()
            .entities
            .get(id)
            .ok_or(Error::Stale("pave surface selection"))?;
        if let Geometry::Surface(surface) = &entity.geometry {
            if lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits)?
                .is_some_and(|trim| trim.underlying != *surface) {
                return Err(Error::Stale("pave trim source"));
            }
            let baked = if entity.placement == Transform::identity() {
                surface.clone()
            } else {
                match lamynus_core::top11::bake_geometry(
                    &Geometry::Surface(surface.clone()),
                    entity.placement,
                    &limits,
                )? {
                    Geometry::Surface(surface) => surface,
                    _ => return Err(Error::Invalid("pave surface")),
                }
            };
            return Ok((*id, baked));
        }
    }
    Err(Error::Missing("pave surface"))
}

fn selected_gems(controller: &Controller, selection: &[ObjectId]) -> Vec<ObjectId> {
    selection
        .iter()
        .copied()
        .filter(|id| gem_record_in(controller.document(), *id).is_some())
        .collect()
}

fn selected_curves(
    controller: &Controller,
    selection: &[ObjectId],
) -> Result<Vec<(ObjectId, Curve)>> {
    let limits = *controller.coordinator.limits();
    let mut curves = Vec::new();
    for id in selection {
        let entity = controller
            .document()
            .entities
            .get(id)
            .ok_or(Error::Stale("pave curve selection"))?;
        let Geometry::Curve(curve) = &entity.geometry else {
            continue;
        };
        let baked = if entity.placement == Transform::identity() {
            curve.clone()
        } else {
            match lamynus_core::top11::bake_geometry(
                &Geometry::Curve(curve.clone()),
                entity.placement,
                &limits,
            )? {
                Geometry::Curve(curve) => curve,
                _ => return Err(Error::Invalid("pave curve")),
            }
        };
        curves.push((*id, baked));
    }
    Ok(curves)
}

/// Split selected curves into one open attractor and closed region edges.
fn document_curve(controller: &Controller, id: ObjectId, limits: &Limits) -> Result<Option<Curve>> {
    let Some(entity) = controller.document().entities.get(&id) else {
        return Ok(None);
    };
    let Geometry::Curve(curve) = &entity.geometry else {
        return Ok(None);
    };
    if entity.placement == Transform::identity() {
        return Ok(Some(curve.clone()));
    }
    match lamynus_core::top11::bake_geometry(&Geometry::Curve(curve.clone()), entity.placement, limits)?
    {
        Geometry::Curve(curve) => Ok(Some(curve)),
        _ => Err(Error::Invalid("pave curve")),
    }
}

fn guide_curves(
    curves: Vec<(ObjectId, Curve)>,
    limits: &Limits,
) -> Result<(Option<(ObjectId, Curve)>, Vec<(ObjectId, Curve)>)> {
    let mut attractor = None;
    let mut edges = Vec::new();
    for (id, curve) in curves {
        if lamynus_core::curve_ops::is_closed(&curve, 1.0e-6, limits)? {
            edges.push((id, curve));
        } else if attractor.is_none() {
            attractor = Some((id, curve));
        } else {
            return Err(Error::Invalid("pave has more than one attractor curve"));
        }
    }
    Ok((attractor, edges))
}

fn instance_for(controller: &Controller, id: ObjectId) -> Result<GemInstance> {
    let entity = controller
        .document()
        .entities
        .get(&id)
        .ok_or(Error::Stale("pave gem"))?;
    if matches!(entity.geometry, Geometry::Instance(_)) {
        return cutter_instance_for(controller, entity)?.ok_or(Error::Invalid("pave needs a gem"));
    }
    let record = gem_record_in(controller.document(), id).ok_or(Error::Invalid("pave needs a gem"))?;
    Ok(GemInstance {
        spec: record.spec,
        placement: entity.placement,
        label: record.asset,
    })
}

pub(super) fn cutter_instance_for(controller: &Controller, entity: &Entity) -> Result<Option<GemInstance>> {
    let Some((record, placement)) = super::gem_placement::guide_gem_source(controller, entity)? else { return Ok(None) };
    let columns: [[f64; 3]; 3] = std::array::from_fn(|column|
        std::array::from_fn(|row| placement.0[row][column]));
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let scales = columns.map(|column| dot(column, column).sqrt());
    let scale = scales[0];
    if !scale.is_finite() || scale <= 1e-12
        || scales.iter().any(|value| !value.is_finite() || (*value - scale).abs() > scale * 1e-7)
        || (0..3).any(|i| ((i + 1)..3).any(|j| dot(columns[i], columns[j]).abs() > scale * scale * 1e-7)) {
        return Err(Error::Unsupported("pave cutter needs a rigid or uniformly scaled gem"));
    }
    let mut rigid = placement;
    for row in &mut rigid.0[..3] { for value in &mut row[..3] { *value /= scale; } }
    Ok(Some(GemInstance { spec: lamynus_core::gem_placement::scale_gem_spec(&record.spec, scale)?,
        placement: rigid, label: record.asset }))
}

#[cfg(feature = "occt-brep")]
struct PaveSurfaceRay {
    affine: Option<(Point3, Point3, Point3, [f64; 2], [[f64; 2]; 2])>,
}

#[cfg(not(feature = "occt-brep"))]
struct PaveSurfaceRay;

#[cfg(not(feature = "occt-brep"))]
impl PaveSurfaceRay {
    fn new(_: &Entity, _: &Limits) -> Result<Self> {
        Err(Error::Unsupported("pave surface intersection requires OCCT"))
    }
}

#[cfg(feature = "occt-brep")]
impl PaveSurfaceRay {
    fn new(source: &Entity, limits: &Limits) -> Result<Self> {
        let Geometry::Surface(local) = &source.geometry else { return Err(Error::Invalid("pave surface")) };
        let world = if source.placement == Transform::identity() { local.clone() } else {
            match lamynus_core::top11::bake_geometry(&source.geometry, source.placement, limits)? {
                Geometry::Surface(surface) => surface,
                _ => return Err(Error::Invalid("pave surface")),
            }
        };
        let p = &world.poles;
        let affine = world.degree == [1, 1] && world.size == [2, 2]
            && world.weights.iter().all(|w| *w == world.weights[0])
            && (0..3).all(|i| (p[0][i] + p[3][i] - p[1][i] - p[2][i]).abs() <= 1e-12);
        if !affine { return Ok(Self { affine: None }); }
        let uv = surface_domain_center(&world);
        let d = lamynus_core::surface_kernel::derivatives(&world, uv[0], uv[1], limits)?;
        Ok(Self { affine: Some((d.point, d.du, d.dv, uv, world.domain)) })
    }

    fn hits(&self, source: &Entity, origin: Point3, direction: Point3, limits: &Limits)
        -> Result<Vec<lamynus_kernel::measurement::SurfaceRayUvHit>> {
        let Some((point, du, dv, uv, domain)) = self.affine else {
            return lamynus_kernel::measurement::surface_ray_hits_uv(&source.geometry, source.placement,
                origin, direction, 1e-7, limits).map_err(|_| Error::Invalid("pave surface intersection"));
        };
        let dot = |a: Point3, b: Point3| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
        let normal = [du[1]*dv[2]-du[2]*dv[1], du[2]*dv[0]-du[0]*dv[2], du[0]*dv[1]-du[1]*dv[0]];
        let divisor = dot(normal, direction);
        let scale = dot(normal, normal).sqrt() * dot(direction, direction).sqrt();
        if !scale.is_finite() || scale <= 1e-20 || divisor.abs() <= scale * 1e-12 {
            return Err(Error::Invalid("pave ray parallel to surface"));
        }
        let distance = dot(normal, std::array::from_fn(|i| point[i] - origin[i])) / divisor;
        if distance < -1e-9 { return Ok(Vec::new()); }
        let distance = distance.max(0.0);
        let hit: Point3 = std::array::from_fn(|i| origin[i] + direction[i] * distance);
        let delta = std::array::from_fn(|i| hit[i] - point[i]);
        let (uu, uv_dot, vv) = (dot(du,du), dot(du,dv), dot(dv,dv));
        let determinant = uu*vv - uv_dot*uv_dot;
        if !determinant.is_finite() || determinant <= 1e-20 { return Err(Error::Invalid("pave surface basis")); }
        let (u, v) = (dot(delta,du), dot(delta,dv));
        let parameters = [uv[0] + (u*vv-v*uv_dot)/determinant,
            uv[1] + (v*uu-u*uv_dot)/determinant];
        if (0..2).any(|axis| parameters[axis] < domain[axis][0] - 1e-9 || parameters[axis] > domain[axis][1] + 1e-9) {
            return Ok(Vec::new());
        }
        Ok(vec![lamynus_kernel::measurement::SurfaceRayUvHit { point: hit, uv: parameters, distance }])
    }
}

#[cfg(feature = "occt-brep")]
fn validate_azure_trim_ring(uv: &[[f64; 2]], trim: &lamynus_core::rhino_semantics::TrimmedSurface) -> Result<()> {
    if trim.underlying.periodic.iter().any(|p| *p) {
        for i in 0..uv.len() { for axis in 0..2 {
            if trim.underlying.periodic[axis]
                && (uv[i][axis] - uv[(i + 1) % uv.len()][axis]).abs()
                    > (trim.underlying.domain[axis][1] - trim.underlying.domain[axis][0]) * 0.5 {
                return Err(Error::Unsupported("azure profile crosses surface seam"));
            }
        }}
    }
    for boundary in std::iter::once(&trim.outer).chain(trim.inners.iter()) {
        for i in 0..uv.len() { for j in 0..boundary.len() {
            if pave_segments_touch(uv[i], uv[(i + 1) % uv.len()], boundary[j], boundary[(j + 1) % boundary.len()]) {
                return Err(Error::Invalid("azure profile crosses surface trim"));
            }
        }}
    }
    for hole in &trim.inners {
        if lamynus_core::rhino_semantics::classify_trim_loop_uv(uv, hole[0])? != Some(false) {
            return Err(Error::Invalid("azure profile encloses surface trim hole"));
        }
    }
    Ok(())
}

#[cfg(feature = "occt-brep")]
fn project_azure_tops(plan: &mut AzurePlan, gems: &[GemInstance], source: &Entity,
    trim: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, limits: &Limits) -> Result<()> {
    let ray = PaveSurfaceRay::new(source, limits)?;
    for (azure, gem) in plan.azures.iter_mut().zip(gems) {
        let axis = gem.basis()[2];
        let mut uv = Vec::with_capacity(azure.top.len());
        for point in &mut azure.top {
            let mut candidates = Vec::new();
            for sign in [-1.0, 1.0] {
                let hits = ray.hits(source, *point, axis.map(|value| value * sign), limits)?;
                candidates.extend(hits.into_iter().filter(|hit| trim.is_none_or(|trim|
                    lamynus_core::rhino_semantics::classify_trim_uv(trim, hit.uv).ok() == Some(Some(true)))));
            }
            candidates.sort_by(|a, b| a.distance.total_cmp(&b.distance));
            let hit = candidates.first().ok_or(Error::Invalid("azure top surface misses profile"))?;
            if candidates.iter().skip(1).any(|other| (other.distance - hit.distance).abs() < 1e-7
                && (0..3).map(|i| (other.point[i] - hit.point[i]).powi(2)).sum::<f64>() > 1e-12) {
                return Err(Error::Invalid("ambiguous azure top surface"));
            }
            uv.push(hit.uv);
            *point = hit.point;
        }
        if let Some(trim) = trim { validate_azure_trim_ring(&uv, trim)?; }
    }
    Ok(())
}

#[cfg(not(feature = "occt-brep"))]
fn project_azure_tops(_: &mut AzurePlan, _: &[GemInstance], _: &Entity,
    _: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, _: &Limits) -> Result<()> {
    Err(Error::Unsupported("azure top surface requires OCCT"))
}

#[cfg(feature = "occt-brep")]
fn project_azure_bottoms(plan: &mut AzurePlan, gems: &[GemInstance], bottom: &Entity,
    trim: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, limits: &Limits) -> Result<()> {
    let ray = PaveSurfaceRay::new(bottom, limits)?;
    for (azure, gem) in plan.azures.iter_mut().zip(gems) {
        let axis = gem.basis()[2];
        let mut uv = Vec::with_capacity(azure.bottom.len());
        for point in &mut azure.bottom {
            let origin = std::array::from_fn(|i| point[i] + axis[i] * azure.depth_mm);
            let direction = axis.map(|v| -v);
            let mut hits = ray.hits(bottom, origin, direction, limits)?;
            if let Some(trim) = trim {
                hits.retain(|hit| lamynus_core::rhino_semantics::classify_trim_uv(trim, hit.uv).ok() == Some(Some(true)));
            }
            hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
            let hit = hits.first().ok_or(Error::Invalid("azure bottom surface misses profile"))?;
            if hits.get(1).is_some_and(|other| (other.distance - hit.distance).abs() < 1e-7) {
                return Err(Error::Invalid("ambiguous azure bottom surface"));
            }
            uv.push(hit.uv);
            *point = hit.point;
        }
        if let Some(trim) = trim {
            let is_point = uv.iter().all(|p| (p[0] - uv[0][0]).hypot(p[1] - uv[0][1]) <= 1e-10);
            if !is_point { validate_azure_trim_ring(&uv, trim)?; }
        }
    }
    Ok(())
}

#[cfg(not(feature = "occt-brep"))]
fn project_azure_bottoms(_: &mut AzurePlan, _: &[GemInstance], _: &Entity,
    _: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, _: &Limits) -> Result<()> {
    Err(Error::Unsupported("azure bottom surface requires OCCT"))
}

#[cfg(feature = "occt-brep")]
fn prong_surface_height(ray: &PaveSurfaceRay, prong: &lamynus_core::gem_pave::PaveProng, source: &Entity,
    trim: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, limits: &Limits) -> Result<f64> {
    let mut candidates = Vec::new();
    for sign in [-1.0, 1.0] {
        let direction = prong.normal.map(|v| v * sign);
        let hits = ray.hits(source, prong.position, direction, limits)?;
        for hit in hits {
            if trim.is_some_and(|trim| lamynus_core::rhino_semantics::classify_trim_uv(trim, hit.uv).ok() != Some(Some(true))) { continue; }
            candidates.push((hit.distance, sign * hit.distance, hit.point));
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let nearest = candidates.first().ok_or(Error::Invalid("prong site misses surface"))?;
    if candidates.iter().skip(1).any(|hit| (hit.0 - nearest.0).abs() < 1e-7
        && (0..3).map(|i| (hit.2[i] - nearest.2[i]).powi(2)).sum::<f64>() > 1e-12) {
        return Err(Error::Invalid("ambiguous prong surface"));
    }
    Ok(nearest.1)
}

#[cfg(not(feature = "occt-brep"))]
fn prong_surface_height(_: &PaveSurfaceRay, _: &lamynus_core::gem_pave::PaveProng, _: &Entity,
    _: Option<&lamynus_core::rhino_semantics::TrimmedSurface>, _: &Limits) -> Result<f64> {
    Err(Error::Unsupported("prong surface intersection requires OCCT"))
}

fn parse_pair(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once('=')?;
    Some((key.trim(), value.trim()))
}

impl GemPaveSession {
    /// Open one builder for the current selection.
    pub fn open(controller: &Controller, tool: PaveTool) -> Result<Self> {
        let selection = controller.selected_ordered();
        let mut surface = None;
        let mut surface_geometry = None;
        let mut gems = Vec::new();
        let mut instances = Vec::new();
        let selected_has_surface = selection.iter().any(|id| controller.document().entities.get(id)
            .is_some_and(|entity| matches!(entity.geometry, Geometry::Surface(_))));
        if tool.uses_surface() && selected_has_surface {
            let (id, geometry) = selected_surface(controller, &selection)?;
            surface = Some(id);
            surface_geometry = Some(geometry);
        }
        if tool.uses_gems() {
            if matches!(tool, PaveTool::Azure | PaveTool::Prong) {
                for id in &selection {
                    let entity = controller.document().entities.get(id).ok_or(Error::Stale("pave gem"))?;
                    if let Some(instance) = cutter_instance_for(controller, entity)? {
                        gems.push(*id);
                        instances.push(instance);
                    }
                }
            } else {
                gems = selected_gems(controller, &selection);
                for id in &gems { instances.push(instance_for(controller, *id)?); }
            }
            if gems.is_empty() && !matches!(tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) {
                return Err(Error::Missing("pave gems"));
            }
        }
        if tool == PaveTool::Prong && !gems.is_empty() && surface.is_none() {
            // Prongs can be derived from the gems alone; the surface is optional.
        }
        let limits = *controller.coordinator.limits();
        let guides = if matches!(tool, PaveTool::Auto | PaveTool::Manual) {
            guide_curves(selected_curves(controller, &selection)?, &limits)?
        } else {
            (None, Vec::new())
        };
        let mut kind = match tool {
            PaveTool::Auto | PaveTool::Manual => {
                let spec = GemSpec::round(1.5, 1.0)?;
                let mut params = PaveParams::new(spec)?;
                params.relax_iterations = if tool == PaveTool::Auto { 4 } else { 0 };
                PaveKind::Stone(params)
            }
            PaveTool::Azure => PaveKind::Azure(AzureParams::new()?),
            PaveTool::Prong => PaveKind::Prong(ProngParams::new()?),
            PaveTool::Sphere => PaveKind::Sphere(SphereParams::new(GemSpec::round(1.5, 1.0)?)?),
            PaveTool::Springs => PaveKind::Spring(SpringParams::new()?),
        };
        let edit = if matches!(tool, PaveTool::Auto | PaveTool::Manual) {
            surface
                .and_then(|id| controller.document().entities.get(&id))
                .and_then(|entity| entity.extensions.get(GEM_PAVE_EXTENSION_SLOT))
                .and_then(|extension| PaveFeature::from_extension(extension).ok())
        } else {
            None
        };
        if let (PaveKind::Stone(params), Some(feature)) = (&mut kind, edit.as_ref()) {
            params.clone_from(&feature.params);
        }
        if let (PaveKind::Stone(params), None, Some(geometry)) = (&mut kind, edit.as_ref(), surface_geometry.as_ref()) {
            params.start_uv = surface_domain_center(geometry);
        }
        if let PaveKind::Stone(params) = &mut kind
            && (guides.0.is_some() || !guides.1.is_empty())
        {
            params.attractor = guides.0.as_ref().map(|(_, curve)| curve.clone());
            params.edge_curves = guides.1.iter().map(|(_, curve)| curve.clone()).collect();
            params.start = if params.attractor.is_some() {
                PaveStart::Curve
            } else {
                PaveStart::Edges
            };
        }
        let attractor_source = guides
            .0
            .as_ref()
            .map(|(id, _)| *id)
            .or_else(|| edit.as_ref().and_then(|feature| feature.attractor_source));
        let edge_sources = if guides.1.is_empty() {
            edit.as_ref()
                .map(|feature| feature.edge_sources.clone())
                .unwrap_or_default()
        } else {
            guides.1.iter().map(|(id, _)| *id).collect()
        };
        let quantity = edit.as_ref().and_then(|feature| feature.quantity);
        let manual_sizes = if tool == PaveTool::Manual {
            let base_size = match &kind {
                PaveKind::Stone(params) => params.base_size_mm,
                _ => 1.5,
            };
            vec![ManualPaveSizeEntry {
                size_mm: base_size,
                quantity,
            }]
        } else {
            Vec::new()
        };
        let mut session = Self {
            tool,
            surface,
            surface_geometry,
            surface_entity: surface.and_then(|id| controller.document().entities.get(&id).cloned()),
            surface_trim: surface.map(|id| lamynus_core::rhino_semantics::trimmed_surface_of(
                &controller.document().entities[&id], &limits)).transpose()?.flatten(),
            surface_stamp: surface.map(|id| controller.document().stamp(id)).transpose()?,
            surface_pick: surface.is_none() && (matches!(tool, PaveTool::Auto | PaveTool::Manual | PaveTool::Springs | PaveTool::Azure) || tool == PaveTool::Prong && gems.is_empty()),
            bottom_surface: None,
            bottom_entity: None,
            bottom_trim: None,
            bottom_stamp: None,
            bottom_pick: tool == PaveTool::Azure && surface.is_some() && gems.is_empty(),
            gem_stamps: gems.iter().map(|id| controller.document().stamp(*id)).collect::<Result<Vec<_>>>()?,
            gem_definitions: if matches!(tool, PaveTool::Azure | PaveTool::Prong | PaveTool::Springs) {
                super::gem_placement::object_pattern_definitions(controller.document(), &gems, &limits)?
            } else { Vec::new() },
            gem_pick: matches!(tool, PaveTool::Springs | PaveTool::Prong) && surface.is_some() && gems.is_empty(),
            spring_template: instances.first().cloned(),
            spring_visibility_id: uuid::Uuid::new_v4(),
            spring_prong_preview: Vec::new(),
            spring_setting_preview: Vec::new(),
            gems,
            gem_instances: instances,
            spring_locked: Default::default(),
            spring_added: Default::default(),
            spring_removed: Default::default(),
            spring_removed_pave_owners: Default::default(),
            spring_removed_prongs: Default::default(),
            spring_initial: None,
            spring_undo: Vec::new(),
            kind,
            layout: None,
            azures: None,
            azure_bodies: std::sync::Arc::new(Vec::new()),
            prongs: None,
            prong_bodies: std::sync::Arc::new(Vec::new()),
            sphere: None,
            sphere_host: None,
            springs: None,
            edit,
            pave_refreshed: false,
            attractor_source,
            edge_sources,
            conflicts: Vec::new(),
            quantity,
            manual_sizes,
            start_point_pick: false,
            direction_origin: None,
            start_inputs: None,
            guide_stamps: Vec::new(),
            style_name: "Classic Hex".to_owned(),
            preview: lamynus_core::gem_pave::PavePreview::Stones,
            brep: cfg!(feature = "occt-brep"),
            preview_meshes: std::sync::OnceLock::new(),
        };
        if matches!(tool, PaveTool::Auto | PaveTool::Manual) {
            session.restore_start_sources(controller)?;
        }
        if tool == PaveTool::Springs && !session.gem_pick && !session.gems.is_empty() {
            session.spring_initial = Some(session.capture_spring_snapshot());
        }
        session.recompute(controller.coordinator.limits())?;
        controller.spring_update_prong_preview(&mut session)?;
        Ok(session)
    }

    fn restore_start_sources(&mut self, controller: &Controller) -> Result<()> {
        self.guide_stamps = self.attractor_source.iter().chain(&self.edge_sources)
            .map(|id| controller.document().stamp(*id)).collect::<Result<_>>()?;
        let seeds = self.edit.as_ref().map(|feature| feature.seed_sources.clone()).unwrap_or_default();
        self.set_seed_sources(controller, seeds)
    }

    fn set_seed_sources(&mut self, controller: &Controller, seeds: Vec<ObjectId>) -> Result<()> {
        let document = controller.document();
        self.gem_stamps = seeds.iter().map(|id| document.stamp(*id)).collect::<Result<_>>()?;
        self.gem_definitions = super::gem_placement::object_pattern_definitions(document, &seeds, controller.coordinator.limits())?;
        self.gem_instances = self.gem_stamps.iter().map(|stamp| {
            cutter_instance_for(controller, document.resolve(stamp)?)?.ok_or(Error::Missing("pavé seed gem"))
        }).collect::<Result<_>>()?;
        self.gems = seeds;
        Ok(())
    }

    fn capture_spring_snapshot(&self) -> SpringEditSnapshot {
        SpringEditSnapshot {
            gems: self.gems.clone(),
            gem_instances: self.gem_instances.clone(),
            spring_locked: self.spring_locked.clone(),
            spring_added: self.spring_added.clone(),
            spring_removed: self.spring_removed.clone(),
            spring_removed_pave_owners: self.spring_removed_pave_owners.clone(),
            spring_removed_prongs: self.spring_removed_prongs.clone(),
        }
    }

    fn push_spring_undo(&mut self) {
        if self.spring_undo.len() >= 128 {
            self.spring_undo.remove(0);
        }
        self.spring_undo.push(self.capture_spring_snapshot());
    }

    fn restore_spring_snapshot(&mut self, snapshot: SpringEditSnapshot) {
        self.gems = snapshot.gems;
        self.gem_instances = snapshot.gem_instances;
        self.spring_locked = snapshot.spring_locked;
        self.spring_added = snapshot.spring_added;
        self.spring_removed = snapshot.spring_removed;
        self.spring_removed_pave_owners = snapshot.spring_removed_pave_owners;
        self.spring_removed_prongs = snapshot.spring_removed_prongs;
        self.spring_visibility_id = uuid::Uuid::new_v4();
    }

    pub fn spring_can_undo(&self) -> bool {
        !self.spring_undo.is_empty()
    }

    pub fn recompute(&mut self, limits: &Limits) -> Result<()> {
        self.preview_meshes.take();
        self.prong_bodies = std::sync::Arc::new(Vec::new());
        self.azure_bodies = std::sync::Arc::new(Vec::new());
        self.pave_refreshed = false;
        match &self.kind {
            PaveKind::Stone(params) => {
                let Some(surface) = self.surface_geometry.as_ref() else {
                    self.layout = None;
                    return Ok(());
                };
                let mut layout = pave_surface(surface, params, limits)?;
                if let Some(trim) = &self.surface_trim {
                    let mut inside = Vec::with_capacity(layout.stations.len());
                    for mut station in layout.stations {
                        if pave_trim_center_inside(surface, trim, station.uv, limits)? {
                            orient_pave_station(&mut station, trim.reversed);
                            if pave_footprint_inside(surface, trim, &station, limits)? { inside.push(station); }
                        }
                    }
                    layout.stations = inside;
                }
                if !self.gem_instances.is_empty() {
                    // Do not generate a second stone on top of a selected seed.
                    let seeds = self.gem_instances.iter().map(|gem| Ok((gem.placement.point([0.; 3])?,
                        gem.spec.length_mm.max(gem.spec.width_mm) * 0.5))).collect::<Result<Vec<_>>>()?;
                    layout.stations.retain(|station| seeds.iter().all(|(center, radius)| {
                        let clearance = radius + station.spec.length_mm.max(station.spec.width_mm) * 0.5 + params.min_spacing_mm;
                        (0..3).map(|i| (station.point[i] - center[i]).powi(2)).sum::<f64>() >= clearance * clearance
                    }));
                }
                if let Some(quantity) = self.quantity {
                    layout.stations.truncate(quantity.max(1));
                }
                if self.tool == PaveTool::Manual && !self.manual_sizes.is_empty() {
                    let multi_or_custom = self.manual_sizes.len() > 1
                        || self.manual_sizes.first().is_some_and(|e| {
                            (e.size_mm - params.base_size_mm).abs() > 1e-6 || e.quantity.is_some()
                        });
                    if multi_or_custom {
                        let ratio = if params.spec.length_mm > 1e-6 {
                            params.spec.depth_mm() / params.spec.length_mm
                        } else {
                            0.65
                        };
                        let mut station_idx = 0usize;
                        let mut all_bounded = true;
                        for entry in &self.manual_sizes {
                            let size = entry.size_mm.clamp(0.3, 15.0);
                            let spec = GemSpec::round(size, (size * ratio).max(0.1))?;
                            match entry.quantity {
                                Some(count) => {
                                    for _ in 0..count {
                                        if station_idx >= layout.stations.len() {
                                            break;
                                        }
                                        layout.stations[station_idx].spec = spec.clone();
                                        station_idx += 1;
                                    }
                                }
                                None => {
                                    all_bounded = false;
                                    while station_idx < layout.stations.len() {
                                        layout.stations[station_idx].spec = spec.clone();
                                        station_idx += 1;
                                    }
                                    break;
                                }
                            }
                        }
                        if all_bounded && self.quantity.is_none() && station_idx > 0 {
                            layout.stations.truncate(station_idx);
                        }
                    }
                }
                self.layout = Some(layout);
                self.azures = None;
                self.prongs = None;
                self.sphere = None;
                self.springs = None;
            }
            PaveKind::Azure(params) => {
                self.azures = if self.gem_instances.is_empty() { None } else {
                    let mut plan = pave_azures(&self.gem_instances, params)?;
                    if plan.azures.len() != self.gems.len() { return Err(Error::Stale("azure gem identities")); }
                    for (azure, id) in plan.azures.iter_mut().zip(&self.gems) { azure.gem = GemId(*id); }
                    if let Some(top) = &self.surface_entity {
                        project_azure_tops(&mut plan, &self.gem_instances, top, self.surface_trim.as_ref(), limits)?;
                    }
                    if let Some(bottom) = &self.bottom_entity {
                        project_azure_bottoms(&mut plan, &self.gem_instances, bottom, self.bottom_trim.as_ref(), limits)?;
                    }
                    if plan.azures.len() as u64 > limits.max_outputs { return Err(Error::Budget("azure bodies")); }
                    let mut usage = lamynus_core::budget::Usage::default();
                    let mut bodies = Vec::with_capacity(plan.azures.len());
                    for (profile, gem) in plan.azures.iter().zip(&self.gem_instances) {
                        let body = lamynus_core::gem_pave::pave_azure_body(profile, gem)?;
                        usage.add(body.validate(limits)?, limits)?;
                        bodies.push(body);
                    }
                    self.azure_bodies = std::sync::Arc::new(bodies);
                    Some(plan)
                };
                self.layout = None;
            }
            PaveKind::Prong(params) => {
                if self.gem_instances.is_empty() { self.prongs = None; return Ok(()); }
                let ids: Vec<_> = self.gems.iter().copied().map(GemId).collect();
                let plan = lamynus_core::gem_pave::pave_prongs_for_sources(&self.gem_instances, &ids, params)?;
                if plan.prongs.len() as u64 > limits.max_outputs { return Err(Error::Budget("pave prong bodies")); }
                let mut usage = lamynus_core::budget::Usage::default();
                let mut bodies = Vec::with_capacity(plan.prongs.len());
                let surface_ray = self.surface_entity.as_ref().map(|source| PaveSurfaceRay::new(source, limits)).transpose()?;
                for prong in &plan.prongs {
                    let base = if let (Some(surface), Some(ray)) = (&self.surface_entity, &surface_ray) {
                        prong_surface_height(ray, prong, surface, self.surface_trim.as_ref(), limits)? - params.drop_mm
                    } else { -params.drop_mm };
                    let body = lamynus_core::gem_pave::pave_prong_body_at(prong, params, base)?;
                    usage.add(body.validate(limits)?, limits)?;
                    bodies.push(body);
                }
                self.prong_bodies = std::sync::Arc::new(bodies);
                self.prongs = Some(plan);
                self.layout = None;
            }
            PaveKind::Sphere(params) => {
                let mut stones = pave_sphere(params)?;
                if let Some((center, radius)) = self.sphere_host {
                    if params.radius_mm != radius { return Err(Error::Invalid("radius is set by the selected sphere")); }
                    let translation = Transform::translation(center);
                    for stone in &mut stones {
                        stone.placement = translation.compose(stone.placement)?;
                    }
                }
                self.sphere = Some(stones);
                self.layout = None;
            }
            PaveKind::Spring(params) => {
                self.springs = match (&self.surface_geometry, self.gem_instances.is_empty()) {
                    (Some(surface), false) => {
                        let locked: Vec<_> = self.gems.iter().map(|id| self.spring_locked.contains(id)).collect();
                        let result = spring_relax_with_locks(surface, &self.gem_instances, params, &locked, limits)?;
                        if let Some(trim) = &self.surface_trim {
                            for gem in &result {
                                let point = gem.placement.point([0., 0., 0.])?;
                                let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, point, limits)?;
                                if lamynus_core::rhino_semantics::classify_trim_uv(trim, projection.parameters)? != Some(true) {
                                    return Err(Error::Invalid("spring gem outside trimmed surface"));
                                }
                            }
                        }
                        Some(result)
                    }
                    (Some(_), true) if !self.spring_removed.is_empty() => Some(Vec::new()),
                    _ => None,
                };
                self.layout = None;
            }
        }
        Ok(())
    }

    pub fn refresh(&mut self, document: &lamynus_core::model::Document, limits: &Limits) -> Result<()> {
        self.preview_meshes.take();
        let surface = self
            .surface_geometry
            .as_ref()
            .ok_or(Error::Missing("pave surface"))?;
        let feature = self.edit.as_ref().ok_or(Error::Missing("pave feature"))?;
        let gem_stamps = feature.gems.iter().map(|gem| document.stamp(gem.object()))
            .collect::<Result<Vec<_>>>()?;
        let mut refresh = refresh_pave_layout(surface, feature, limits)?;
        for station in &mut refresh.stations {
            if let Some(gem) = station.gem {
                station.spec = gem_record_in(document, gem.object())
                    .ok_or(Error::Stale("pave gem record"))?.spec;
                if self.surface_trim.as_ref().is_some_and(|trim| trim.reversed) {
                    orient_pave_station(station, true);
                }
                let entity = document.entities.get(&gem.object()).ok_or(Error::Stale("pave gem"))?;
                if let Some(extension) = entity.extensions.get(PAVE_FRAME_SLOT) {
                    let frame = PaveGemFrame::from_extension(extension)?;
                    if frame.surface == feature.surface {
                        if frame.recorded != entity.placement { return Err(Error::Stale("pave gem frame")); }
                        station.transform = station.transform.compose(frame.local)?;
                    }
                }
                if let Some(owner) = document.history.owner(gem.object())
                    && let Some(recipe) = document.history.recipes.get(&owner)
                    && recipe.command == lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND {
                    if recipe.state != lamynus_core::history::EvaluationState::Clean || recipe.policy.lock {
                        return Err(Error::Stale("Gem Control History"));
                    }
                    for input in &recipe.inputs { document.resolve(&input.source)?; }
                    let Some(lamynus_core::request::Value::Text(text)) = recipe.parameters.get("control") else {
                        return Err(Error::Invalid("gem control recipe"));
                    };
                    let control: lamynus_core::gem_placement::GemControlRecipe = serde_json::from_str(text)
                        .map_err(|_| Error::Invalid("gem control recipe"))?;
                    station.transform = control.frame_with(gem.object(), station.transform,
                        |id| document.entities.get(&id).ok_or(Error::Stale("gem control guide")), limits)?;
                }
            }
        }
        if let Some(trim) = &self.surface_trim {
            let mut inside = Vec::with_capacity(refresh.stations.len());
            for mut station in refresh.stations {
                if pave_trim_center_inside(surface, trim, station.uv, limits)? {
                    if pave_footprint_inside(surface, trim, &station, limits)? {
                        inside.push(station);
                    } else if let Some(gem) = station.gem { refresh.conflicts.push(gem); }
                } else if let Some(gem) = station.gem {
                    refresh.conflicts.push(gem);
                }
            }
            refresh.stations = inside;
        }
        self.layout = Some(PaveLayout {
            params: feature.params.clone(),
            stations: refresh.stations,
        });
        self.conflicts = refresh.conflicts;
        self.gem_stamps = gem_stamps;
        for id in &feature.seed_sources {
            self.gem_stamps.push(document.stamp(*id)?);
        }
        self.pave_refreshed = true;
        Ok(())
    }

    pub(crate) fn pave_guide_inside(&self, uv: [f64; 2]) -> bool {
        self.surface_trim.as_ref().is_none_or(|trim|
            matches!(lamynus_core::rhino_semantics::classify_trim_uv(trim, uv), Ok(Some(true))))
    }

    pub fn preview_count(&self) -> usize {
        if let Some(layout) = &self.layout {
            return layout.stations.len();
        }
        if let Some(plan) = &self.azures {
            return plan.azures.len();
        }
        if let Some(plan) = &self.prongs {
            return plan.prongs.len();
        }
        if let Some(gems) = &self.sphere {
            return gems.len();
        }
        if let Some(gems) = &self.springs {
            return gems.len();
        }
        0
    }

    pub fn summary(&self) -> String {
        match &self.kind {
            PaveKind::Stone(params) => format!(
                "{} stones · {} pattern · {:.2} mm spacing",
                self.preview_count(),
                params.pattern.label(),
                params.spacing_mm
            ),
            PaveKind::Azure(params) => format!(
                "{} azures · {:.2} mm deep · {}",
                self.preview_count(),
                params.azure_depth_mm,
                if params.hexagonal { "hex" } else { "round" }
            ),
            PaveKind::Prong(params) => format!(
                "{} prongs · {:.2} mm high · fillet {:.2}",
                self.preview_count(),
                params.height_mm,
                params.fillet
            ),
            PaveKind::Sphere(params) => format!(
                "{} stones · R {:.2} mm",
                self.preview_count(),
                params.radius_mm
            ),
            PaveKind::Spring(params) => format!(
                "{} stones · {:.2} mm spacing",
                self.preview_count(),
                params.spacing_mm
            ),
        }
    }

    pub fn prompt(&self) -> String {
        if let Some((mode, inputs)) = &self.start_inputs {
            return format!("{}: select {mode:?} ({}), Enter to finish", self.tool.title(), inputs.len());
        }
        if self.start_point_pick {
            return if self.direction_origin.is_some() { "Move to rotate, click to set direction".into() }
                else { "Pick the first gem on the surface".into() };
        }
        if self.bottom_pick { return format!("{}: select the bottom surface", self.tool.title()); }
        if self.surface_pick { return format!("{}: select a surface", self.tool.title()); }
        if self.gem_pick { return format!("{}: select gems, then press Enter", self.tool.title()); }
        format!("{}: {} · Apply/Cancel", self.tool.title(), self.summary())
    }

    pub fn world_preview(&self) -> Vec<(GemMesh, Transform)> {
        self.shared_world_preview().iter().map(|(mesh, transform)| ((**mesh).clone(), *transform)).collect()
    }

    fn shared_world_preview(&self) -> &[(std::sync::Arc<GemMesh>, Transform)] {
        self.preview_meshes.get_or_init(|| {
            let mut meshes: Vec<(GemSpec, std::sync::Arc<GemMesh>)> = Vec::new();
            let stones = self.layout.iter().flat_map(|layout| layout.stations.iter().map(|s| (&s.spec, s.transform)))
                .chain(self.sphere.iter().flat_map(|gems| gems.iter().map(|g| (&g.spec, g.placement))))
                .chain(self.springs.iter().flat_map(|gems| gems.iter().map(|g| (&g.spec, g.placement))));
            stones.filter_map(|(spec, transform)| {
                let mesh = if let Some((_, mesh)) = meshes.iter().find(|(existing, _)| existing == spec) {
                    mesh.clone()
                } else {
                    let mesh = std::sync::Arc::new(build_mesh(spec).ok()?);
                    meshes.push((spec.clone(), mesh.clone()));
                    mesh
                };
                Some((mesh, transform))
            }).collect()
        })
    }
}

impl Controller {
    pub(super) fn dispatch_shared_pave(&mut self, input: &str) -> Option<Result<()>> {
        let mut tokens = input.split_whitespace();
        let command = tokens.next()?.trim_start_matches('_');
        let feature = PaveTool::command_name(command).or_else(|| {
            PaveTool::ALL.iter().find(|tool| tool.command().eq_ignore_ascii_case(command)).map(|tool| tool.command())
        })?;
        let options: Vec<_> = tokens.map(|token| token.trim_start_matches('_')).collect();
        if options.iter().enumerate().any(|(index, option)|
            matches!(option.to_ascii_lowercase().as_str(), "enter" | "apply" | "commit" | "cancel" | "esc" | "abort")
                && index + 1 != options.len()) {
            return Some(Err(Error::Invalid("pave macro terminal option")));
        }
        Some((|| {
            self.dispatch_gem_pave(feature)?;
            for option in options {
                let normalized = if let Some((key, value)) = option.split_once('=') {
                    format!("{}={}", key, value.trim_start_matches('_'))
                } else { option.to_owned() };
                let result = if normalized.eq_ignore_ascii_case("surface") {
                    self.gem_pave_request_surface()
                } else if normalized.eq_ignore_ascii_case("bottom") && feature == PaveTool::Azure.command() {
                    self.gem_pave_request_bottom()
                } else if normalized.eq_ignore_ascii_case("gems") && matches!(feature, "BuilderGemSprings" | "BuilderPaveAzureBuilder" | "BuilderPaveProngBuilder") {
                    self.gem_springs_request_gems()
                } else {
                    self.gem_pave_text(&normalized).unwrap_or(Err(Error::Invalid("pave macro option")))
                };
                if let Err(error) = result { self.gem_pave_cancel(); return Err(error); }
            }
            Ok(())
        })())
    }

    pub fn gem_pave_needs_surface(&self) -> bool {
        self.gem_pave.as_ref().is_some_and(|session| session.surface_pick || session.bottom_pick)
    }

    pub fn gem_pave_needs_start_point(&self) -> bool {
        self.gem_pave
            .as_ref()
            .is_some_and(|session| session.start_point_pick && !session.surface_pick && !session.bottom_pick)
    }

    pub(crate) fn pave_request_inputs(&mut self, mode: PaveStart) -> Result<()> {
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("pavé session"))?;
        if session.tool != PaveTool::Auto || session.surface.is_none() || session.surface_pick || mode == PaveStart::BaseDirection {
            return Err(Error::Invalid("select an Auto Pavé surface first"));
        }
        session.start_point_pick = false;
        session.direction_origin = None;
        session.start_inputs = Some((mode, Vec::new()));
        Ok(())
    }

    pub(crate) fn pave_pick_input(&mut self, id: ObjectId) -> Result<()> {
        let stamp = self.document().stamp(id)?;
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("pavé session"))?;
        let (mode, inputs) = session.start_inputs.as_mut().ok_or(Error::Missing("pavé start mode"))?;
        if let Some(index) = inputs.iter().position(|s| s.object == id) {
            inputs.remove(index);
        } else {
            if inputs.len() >= lamynus_core::gem_pave::MAX_PAVE_GEMS { return Err(Error::Budget("pavé start inputs")); }
            if *mode == PaveStart::Curve { inputs.clear(); }
            inputs.push(stamp);
        }
        Ok(())
    }

    pub(crate) fn pave_finish_inputs(&mut self) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("pavé session"))?;
        let (mode, inputs) = session.start_inputs.take().ok_or(Error::Missing("pavé start mode"))?;
        let document = self.document();
        document.resolve(&session.surface_stamp.ok_or(Error::Missing("pavé surface"))?)?;
        for stamp in &inputs { document.resolve(stamp)?; }
        let ids: Vec<_> = inputs.iter().map(|s| s.object).collect();
        if ids.is_empty() { return Err(Error::Missing("select pavé inputs first")); }
        let limits = self.coordinator.limits();
        let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("pavé surface"))?;
        let PaveKind::Stone(params) = &mut session.kind else { return Err(Error::Invalid("pavé start")); };
        params.start = mode;
        if mode == PaveStart::SeedGems {
            if session.edit.as_ref().is_some_and(|feature| feature.gems.iter().any(|g| ids.contains(&g.object()))) {
                return Err(Error::Invalid("select seed gems outside the edited layout"));
            }
            params.seeds.clear();
            for stamp in &inputs {
                let gem = cutter_instance_for(self, document.resolve(stamp)?)?.ok_or(Error::Missing("pavé seed gem"))?;
                let center = gem.placement.point([0.; 3])?;
                let uv = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, center, limits)?.parameters;
                if let Some(trim) = &session.surface_trim
                    && lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? != Some(true) {
                    return Err(Error::Invalid("seed outside trimmed surface"));
                }
                params.seeds.push(uv);
            }
            session.set_seed_sources(self, ids)?;
        } else {
            let (guide, edges) = guide_curves(selected_curves(self, &ids)?, limits)?;
            if mode == PaveStart::Curve {
                let (id, curve) = guide.ok_or(Error::Missing("select an open attractor curve"))?;
                session.attractor_source = Some(id);
                params.attractor = Some(curve);
            } else {
                if edges.len() != ids.len() || edges.len() > 32 { return Err(Error::Invalid("select up to 32 closed boundary curves")); }
                session.edge_sources = ids;
                params.edge_curves = edges.into_iter().map(|(_, curve)| curve).collect();
            }
            session.guide_stamps = session.attractor_source.iter().chain(&session.edge_sources)
                .map(|id| document.stamp(*id)).collect::<Result<_>>()?;
        }
        self.gem_pave_set(session)
    }

    pub fn gem_pave_request_start_point(&mut self) -> Result<()> {
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("pave session"))?;
        if !matches!(session.tool, PaveTool::Auto | PaveTool::Manual) {
            return Err(Error::Invalid("pave start point picker"));
        }
        if session.surface_geometry.is_none() {
            return Err(Error::Missing("select a pave surface first"));
        }
        session.start_inputs = None;
        session.direction_origin = None;
        session.start_point_pick = true;
        session.surface_pick = false;
        Ok(())
    }

    pub(crate) fn cancel_pave_start(&mut self) {
        if let Some(session) = &mut self.gem_pave {
            session.start_point_pick = false;
            session.start_inputs = None;
            if session.tool == PaveTool::Sphere { session.surface_pick = false; }
            session.direction_origin = None;
        }
    }

    pub fn gem_pave_pick_start_point(&mut self, point: Point3) -> Result<()> {
        let session = self.gem_pave.as_ref().ok_or(Error::Missing("pave session"))?;
        let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("pave surface"))?;
        let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, point, self.coordinator.limits())?;
        self.gem_pave_pick_uv(projection.parameters)
    }

    pub(crate) fn gem_pave_pick_uv(&mut self, uv: [f64; 2]) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("pave session"))?;
        self.document().resolve(&session.surface_stamp.ok_or(Error::Missing("pave surface"))?)?;
        if let Some(trim) = &session.surface_trim
            && lamynus_core::rhino_semantics::classify_trim_uv(trim, uv)? != Some(true)
        {
            return Err(Error::Invalid("pave start outside trimmed surface"));
        }
        let PaveKind::Stone(params) = &mut session.kind else { return Err(Error::Invalid("pave start")); };
        if let Some(origin) = session.direction_origin {
            params.angle_deg = pave_direction_angle(origin, uv)?;
            params.start_uv = origin;
        } else if session.tool == PaveTool::Auto && session.start_point_pick {
            session.direction_origin = Some(uv);
            self.gem_pave = Some(session);
            return Ok(());
        } else {
            params.start_uv = uv;
        }
        params.start = PaveStart::BaseDirection;
        session.start_point_pick = false;
        session.direction_origin = None;
        self.gem_pave_set(session)
    }

    pub fn gem_springs_needs_gems(&self) -> bool {
        self.gem_pave.as_ref().is_some_and(|session| matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong)
            && session.gem_pick && !session.surface_pick && !session.bottom_pick)
    }

    pub fn gem_pave_can_pick_gem(&self, id: ObjectId) -> bool {
        let Some(session) = &self.gem_pave else { return false };
        if matches!(session.tool, PaveTool::Azure | PaveTool::Prong | PaveTool::Springs) {
            self.document().entities.get(&id).is_some_and(|entity| cutter_instance_for(self, entity).ok().flatten().is_some())
        } else { gem_record_in(self.document(), id).is_some() }
    }

    pub fn gem_springs_request_gems(&mut self) -> Result<()> {
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("gem springs session"))?;
        if !matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) { return Err(Error::Invalid("pave gem picker")); }
        if !session.spring_added.is_empty() || !session.spring_removed.is_empty() {
            return Err(Error::Invalid("apply or cancel spring additions and removals first"));
        }
        session.gem_pick = true;
        session.surface_pick = false;
        session.bottom_pick = false;
        session.gems.clear();
        session.gem_stamps.clear();
        session.gem_definitions.clear();
        session.gem_instances.clear();
        session.spring_locked.clear();
        session.spring_initial = None;
        session.spring_undo.clear();
        session.spring_template = None;
        session.springs = None;
        session.spring_prong_preview.clear();
        session.spring_setting_preview.clear();
        session.preview_meshes.take();
        self.clear_selection();
        Ok(())
    }

    pub fn gem_springs_pick_gem(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("gem springs session"))?;
        if !matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) || !session.gem_pick || session.surface_pick || session.bottom_pick { return Err(Error::Invalid("pave gem picker")); }
        if let Some(index) = session.gems.iter().position(|current| *current == id) {
            session.gems.remove(index);
            session.gem_stamps.remove(index);
            session.gem_instances.remove(index);
            session.spring_locked.remove(&id);
        } else {
            if session.gems.len() >= lamynus_core::gem_pave::MAX_PAVE_GEMS { return Err(Error::Budget("spring gems")); }
            let instance = if matches!(session.tool, PaveTool::Azure | PaveTool::Prong) {
                cutter_instance_for(self, self.document().entities.get(&id).ok_or(Error::Stale("pave gem"))?)?
                    .ok_or(Error::Invalid("pave needs a gem"))?
            } else { instance_for(self, id)? };
            session.gem_instances.push(instance);
            session.gem_stamps.push(self.document().stamp(id)?);
            session.gems.push(id);
        }
        if matches!(session.tool, PaveTool::Azure | PaveTool::Prong | PaveTool::Springs) {
            session.gem_definitions = super::gem_placement::object_pattern_definitions(self.document(), &session.gems, self.coordinator.limits())?;
        }
        self.select_objects(&session.gems)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    pub fn gem_springs_finish_gems(&mut self) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("gem springs session"))?;
        if !session.gem_pick { return Err(Error::Invalid("gem springs picker")); }
        if session.surface_pick { return Err(Error::Missing("select a pave surface")); }
        if session.gems.is_empty() { return Err(Error::Missing("select spring gems")); }
        for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
        if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
        if let Some(stamp) = &session.bottom_stamp { self.document().resolve(stamp)?; }
        if matches!(session.tool, PaveTool::Azure | PaveTool::Prong | PaveTool::Springs) {
            super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        }
        session.gem_pick = false;
        session.spring_template = session.gem_instances.first().cloned();
        if session.tool == PaveTool::Springs {
            session.spring_initial = Some(session.capture_spring_snapshot());
            session.spring_undo.clear();
        }
        session.spring_visibility_id = uuid::Uuid::new_v4();
        session.surface_pick = session.surface.is_none();
        session.recompute(self.coordinator.limits())?;
        self.spring_update_prong_preview(&mut session)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    fn gem_springs_working_session(&self) -> Result<GemPaveSession> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("gem springs session"))?;
        if session.tool != PaveTool::Springs || session.gem_pick || session.surface_pick {
            return Err(Error::Invalid("gem springs editing step"));
        }
        if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
        for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
        super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        let preview = session.springs.as_ref().ok_or(Error::Missing("spring preview"))?;
        if preview.len() != session.gem_instances.len() { return Err(Error::Invalid("spring preview count")); }
        for (working, current) in session.gem_instances.iter_mut().zip(preview) {
            working.placement = current.placement;
        }
        Ok(session)
    }

    pub(crate) fn gem_springs_visibility_id(&self) -> Option<uuid::Uuid> {
        self.gem_pave.as_ref().filter(|session| session.tool == PaveTool::Springs
            && !session.gem_pick && session.springs.is_some()).map(|session| session.spring_visibility_id)
    }

    pub(crate) fn gem_springs_hides_root(&self, id: ObjectId) -> bool {
        self.gem_springs_visibility_id().is_some() && self.gem_pave.as_ref()
            .is_some_and(|session| session.gem_stamps.iter().any(|stamp| stamp.object == id)
                || session.spring_prong_preview.iter().any(|(stamp, _, _)| stamp.object == id)
                || session.spring_setting_preview.iter().any(|(_, stamp, _)| stamp.object == id)
                || session.spring_removed_prongs.values().flatten().any(|stamp| stamp.object == id))
    }

    pub fn gem_springs_toggle_lock(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_springs_working_session()?;
        if !session.gems.contains(&id) { return Err(Error::Invalid("spring gem")); }
        session.push_spring_undo();
        if !session.spring_locked.remove(&id) { session.spring_locked.insert(id); }
        self.gem_pave_set(session)
    }

    /// Move a preview stone to the closest source-surface point and lock it.
    pub fn gem_springs_move_to(&mut self, id: ObjectId, point: Point3) -> Result<()> {
        let mut session = self.gem_springs_working_session()?;
        let index = session.gems.iter().position(|current| *current == id).ok_or(Error::Invalid("spring gem"))?;
        let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("spring surface"))?;
        let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, point, self.coordinator.limits())?;
        if let Some(trim) = &session.surface_trim
            && lamynus_core::rhino_semantics::classify_trim_uv(trim, projection.parameters)? != Some(true) {
            return Err(Error::Invalid("spring gem outside trimmed surface"));
        }
        session.push_spring_undo();
        for axis in 0..3 { session.gem_instances[index].placement.0[axis][3] = projection.point[axis]; }
        session.spring_locked.insert(id);
        self.gem_pave_set(session)
    }

    /// Resize a single preview stone proportionally, retaining its current frame.
    pub fn gem_springs_resize_length(&mut self, id: ObjectId, length_mm: f64) -> Result<()> {
        if !length_mm.is_finite() || length_mm <= 0.0 { return Err(Error::Invalid("spring gem size")); }
        let mut session = self.gem_springs_working_session()?;
        let index = session.gems.iter().position(|current| *current == id).ok_or(Error::Invalid("spring gem"))?;
        let preview_length = session.springs.as_ref().ok_or(Error::Missing("spring preview"))?[index].spec.length_mm;
        let scale = length_mm / preview_length;
        session.push_spring_undo();
        session.gem_instances[index].spec = lamynus_core::gem_placement::scale_gem_spec(&session.gem_instances[index].spec, scale)?;
        session.recompute(self.coordinator.limits())?;
        let actual = session.springs.as_ref().ok_or(Error::Missing("spring preview"))?[index].spec.length_mm;
        if (actual - length_mm).abs() > 1e-9 * length_mm.max(1.0) { return Err(Error::Invalid("spring gem size outside limits")); }
        self.spring_update_prong_preview(&mut session)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    /// Add a temporary stone at the projected source-surface point.
    pub fn gem_springs_add_at(&mut self, point: Point3) -> Result<ObjectId> {
        let mut session = self.gem_springs_working_session()?;
        if session.gems.len() >= lamynus_core::gem_pave::MAX_PAVE_GEMS { return Err(Error::Budget("spring gems")); }
        let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("spring surface"))?;
        let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, point, self.coordinator.limits())?;
        if let Some(trim) = &session.surface_trim
            && lamynus_core::rhino_semantics::classify_trim_uv(trim, projection.parameters)? != Some(true) {
            return Err(Error::Invalid("spring gem outside trimmed surface"));
        }
        let nearest = session.gem_instances.iter().min_by(|a, b| {
            let distance = |gem: &GemInstance| (0..3).map(|i| (gem.placement.0[i][3] - projection.point[i]).powi(2)).sum::<f64>();
            distance(a).total_cmp(&distance(b))
        }).or(session.spring_template.as_ref()).ok_or(Error::Missing("spring gem template"))?;
        let mut gem = nearest.clone();
        for axis in 0..3 { gem.placement.0[axis][3] = projection.point[axis]; }
        session.push_spring_undo();
        let id = ObjectId::new();
        session.gems.push(id);
        session.gem_instances.push(gem);
        session.spring_added.insert(id);
        self.gem_pave_set(session)?;
        Ok(id)
    }

    pub fn gem_springs_add_from_ray(&mut self, ray: lamynus_scene::camera::Ray, witness: Point3) -> Result<ObjectId> {
        self.gem_springs_working_session()?;
        let (point, _) = self.pave_surface_hit(ray, witness)?;
        self.gem_springs_add_at(point)
    }

    /// Resolve the viewport ray against the selected source, including trim boundaries.
    #[cfg(feature = "occt-brep")]
    pub(crate) fn pave_surface_hit(&self, ray: lamynus_scene::camera::Ray, _witness: Point3) -> Result<(Point3, [f64; 2])> {
        let session = self.gem_pave.as_ref().ok_or(Error::Missing("pave session"))?;
        self.document().resolve(&session.surface_stamp.ok_or(Error::Missing("pave surface"))?)?;
        let id = session.surface.ok_or(Error::Missing("pave surface"))?;
        let entity = self.document().entities.get(&id).ok_or(Error::Stale("pave surface"))?;
        let limits = self.coordinator.limits();
        let tolerance = self.document().effective_tolerance()?.absolute_mm;
        let _permit = self.coordinator.external_memory_account().try_acquire_surface_snap()?;
        let mut hits = lamynus_kernel::measurement::surface_ray_hits_uv(&entity.geometry, entity.placement,
            ray.origin, ray.direction, tolerance, limits).map_err(|_| Error::Invalid("pave surface ray"))?;
        hits.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        for hit in hits {
            if let Some(trim) = &session.surface_trim
                && lamynus_core::rhino_semantics::classify_trim_uv(trim, hit.uv)? != Some(true) { continue; }
            let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("pave surface"))?;
            let witness = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, hit.point, limits)?;
            if witness.distance > tolerance { return Err(Error::Invalid("pave surface projection")); }
            return Ok((hit.point, hit.uv));
        }
        Err(Error::Missing("point on the selected pave surface"))
    }

    /// Without OCCT, admit a display witness only when its source projection lies on the ray.
    #[cfg(not(feature = "occt-brep"))]
    pub(crate) fn pave_surface_hit(&self, ray: lamynus_scene::camera::Ray, witness: Point3) -> Result<(Point3, [f64; 2])> {
        let session = self.gem_pave.as_ref().ok_or(Error::Missing("pave session"))?;
        self.document().resolve(&session.surface_stamp.ok_or(Error::Missing("pave surface"))?)?;
        let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("spring surface"))?;
        let projected = lamynus_core::curve_surface_ops::closest_point_on_surface(surface, witness, self.coordinator.limits())?;
        let delta: Point3 = std::array::from_fn(|i| projected.point[i] - ray.origin[i]);
        let norm_sq: f64 = ray.direction.iter().map(|value| value * value).sum();
        if !norm_sq.is_finite() || norm_sq <= 1e-24 { return Err(Error::Invalid("spring surface ray")); }
        let along: f64 = (0..3).map(|i| delta[i] * ray.direction[i]).sum::<f64>() / norm_sq;
        let error = (0..3).map(|i| (delta[i] - along * ray.direction[i]).powi(2)).sum::<f64>().sqrt();
        if along < 0. || error > self.document().effective_tolerance()?.absolute_mm {
            return Err(Error::Invalid("spring surface ray requires source refinement"));
        }
        if let Some(trim) = &session.surface_trim
            && lamynus_core::rhino_semantics::classify_trim_uv(trim, projected.parameters)? != Some(true) {
            return Err(Error::Invalid("pave point outside trimmed surface"));
        }
        Ok((projected.point, projected.parameters))
    }

    /// Remove a stone from the preview; the document changes only on Apply.
    pub fn gem_springs_remove(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_springs_working_session()?;
        let index = session.gems.iter().position(|current| *current == id).ok_or(Error::Invalid("spring gem"))?;
        let snapshot = session.capture_spring_snapshot();
        if !session.spring_added.remove(&id) {
            let entity = self.document().entities.get(&id).ok_or(Error::Stale("spring gem"))?;
            self.ensure_layer_writable(entity.attributes.layer)?;
            let owners = spring_gem_pave_owners(self, id)?;
            let prongs = spring_removal_prongs(self, id)?;
            if !prongs.is_empty() { session.spring_visibility_id = uuid::Uuid::new_v4(); }
            for stamp in &owners {
                let owner = self.document().resolve(stamp)?;
                self.ensure_layer_writable(owner.attributes.layer)?;
            }
            session.spring_removed_pave_owners.insert(id, owners);
            session.spring_removed_prongs.insert(id, prongs);
            session.spring_removed.insert(id);
        }
        if session.spring_undo.len() >= 128 {
            session.spring_undo.remove(0);
        }
        session.spring_undo.push(snapshot);
        session.gems.remove(index);
        session.gem_instances.remove(index);
        session.spring_locked.remove(&id);
        self.gem_pave_set(session)
    }

    /// Undo the last interactive stone edit (move, lock, resize, add, remove) in Gem Springs.
    pub fn gem_springs_undo_last(&mut self) -> Result<()> {
        let mut session = self.gem_springs_working_session()?;
        let snapshot = session
            .spring_undo
            .pop()
            .ok_or(Error::Missing("no spring edit to undo"))?;
        session.restore_spring_snapshot(snapshot);
        self.gem_pave_set(session)
    }

    pub fn gem_pave_request_surface(&mut self) -> Result<()> {
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("pave session"))?;
        if !matches!(session.tool, PaveTool::Auto | PaveTool::Manual | PaveTool::Springs | PaveTool::Azure | PaveTool::Prong | PaveTool::Sphere) {
            return Err(Error::Invalid("pave surface picker"));
        }
        session.start_inputs = None;
        session.start_point_pick = false;
        session.direction_origin = None;
        session.surface_pick = true;
        session.bottom_pick = false;
        if session.tool != PaveTool::Springs { session.gem_pick = false; }
        Ok(())
    }

    pub fn gem_pave_request_bottom(&mut self) -> Result<()> {
        let session = self.gem_pave.as_mut().ok_or(Error::Missing("pave session"))?;
        if session.tool != PaveTool::Azure { return Err(Error::Invalid("azure bottom picker")); }
        session.bottom_pick = true;
        session.surface_pick = false;
        session.gem_pick = false;
        Ok(())
    }

    pub fn gem_pave_pick_surface(&mut self, id: ObjectId) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("pave session"))?;
        if let PaveKind::Sphere(params) = &mut session.kind {
            let (center, radius) = pave_sphere_source(self, id)?;
            params.radius_mm = radius;
            session.sphere_host = Some((center, radius));
            session.surface = Some(id);
            session.surface_stamp = Some(self.document().stamp(id)?);
            session.surface_pick = false;
            return self.gem_pave_set(session);
        }
        let (source, surface) = selected_surface(self, &[id])?;
        if session.bottom_pick {
            if session.surface == Some(source) { return Err(Error::Invalid("select a different bottom surface")); }
            if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
            for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
            super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
            let entity = self.document().entities.get(&source).ok_or(Error::Stale("azure bottom surface"))?;
            session.bottom_surface = Some(source);
            session.bottom_entity = Some(entity.clone());
            session.bottom_trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, self.coordinator.limits())?;
            session.bottom_stamp = Some(self.document().stamp(source)?);
            session.bottom_pick = false;
            if session.gems.is_empty() { session.gem_pick = true; }
            session.recompute(self.coordinator.limits())?;
            self.gem_pave = Some(session);
            return Ok(());
        }
        if !session.surface_pick { return Err(Error::Invalid("pave surface picker")); }
        let source_changed = session.surface != Some(source);
        session.surface = Some(source);
        session.surface_geometry = Some(surface);
        session.surface_entity = self.document().entities.get(&source).cloned();
        session.surface_trim = lamynus_core::rhino_semantics::trimmed_surface_of(
            &self.document().entities[&source], self.coordinator.limits())?;
        session.surface_stamp = Some(self.document().stamp(source)?);
        session.surface_pick = false;
        if session.tool == PaveTool::Azure && session.bottom_surface.is_none() { session.bottom_pick = true; }
        else if matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) && session.gems.is_empty() { session.gem_pick = true; }
        if matches!(session.tool, PaveTool::Springs | PaveTool::Azure | PaveTool::Prong) {
            for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
            super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        }
        session.edit = if matches!(session.tool, PaveTool::Auto | PaveTool::Manual) {
            self.document().entities.get(&source)
                .and_then(|entity| entity.extensions.get(GEM_PAVE_EXTENSION_SLOT))
                .and_then(|extension| PaveFeature::from_extension(extension).ok())
        } else { None };
        if let (PaveKind::Stone(params), Some(feature)) = (&mut session.kind, &session.edit) {
            *params = feature.params.clone();
            session.quantity = feature.quantity;
            session.attractor_source = feature.attractor_source;
            session.edge_sources = feature.edge_sources.clone();
        }
        if source_changed && session.edit.is_none()
            && let (PaveKind::Stone(params), Some(geometry)) = (&mut session.kind, &session.surface_geometry) {
            params.start_uv = surface_domain_center(geometry);
        }
        if matches!(session.tool, PaveTool::Auto | PaveTool::Manual) {
            if source_changed && session.edit.is_none() && !session.gems.is_empty() && let PaveKind::Stone(params) = &mut session.kind {
                params.seeds.clear();
                params.start = PaveStart::BaseDirection;
            }
            session.restore_start_sources(self)?;
        }
        if session.tool == PaveTool::Springs && session.gem_pick {
            session.springs = None;
            session.preview_meshes.take();
        } else { session.recompute(self.coordinator.limits())?; self.spring_update_prong_preview(&mut session)?; }
        self.gem_pave = Some(session);
        Ok(())
    }

    pub fn dispatch_gem_pave(&mut self, feature: &str) -> Result<()> {
        let tool = PaveTool::ALL
            .into_iter()
            .find(|tool| tool.command() == feature)
            .ok_or(Error::Invalid("pave command"))?;
        if self.is_running() {
            return Err(Error::Busy);
        }
        let session = GemPaveSession::open(self, tool)?;
        self.gem_pave = Some(session);
        self.command_run = self.command_run.wrapping_add(1);
        Ok(())
    }

    pub fn gem_pave_session(&self) -> Option<&GemPaveSession> {
        self.gem_pave.as_ref()
    }

    pub fn gem_pave_session_mut(&mut self) -> Option<&mut GemPaveSession> {
        self.gem_pave.as_mut().map(|session| {
            session.preview_meshes.take();
            session
        })
    }

    pub fn gem_pave_cancel(&mut self) -> bool {
        self.gem_pave.take().is_some()
    }

    /// Built-in plus user styles shown in the Auto/Manual window.
    pub fn gem_pave_style_names(&self) -> Vec<String> {
        self.pave_style_library.names()
    }

    pub fn gem_pave_style_error(&self) -> Option<&str> {
        self.pave_style_error.as_deref()
    }

    /// Viewport handles for the sphere builder: radius at the equator and stone count at
    /// the north pole. They feed the same fields as the panel, so drag and typed edit agree.
    pub fn gem_pave_handles(&self) -> Vec<lamynus_core::builder::BuilderHandle> {
        let Some(session) = &self.gem_pave else {
            return Vec::new();
        };
        let PaveKind::Sphere(params) = &session.kind else {
            return Vec::new();
        };
        if session.surface_pick { return Vec::new(); }
        let center = session.sphere_host.map_or([0.; 3], |(center, _)| center);
        let radius = params.radius_mm;
        let mut handles = vec![lamynus_core::builder::BuilderHandle {
            name: "pave_sphere_radius",
            field: "radius",
            label: "Radius",
            position: [radius, 0.0, 0.0],
            axis: [1.0, 0.0, 0.0],
            value: radius,
            min: 1.0,
            max: 100.0,
            scale: 1.0,
        }];
        if session.sphere_host.is_some() { handles.clear(); }
        if let Some(count) = params.count {
            handles.push(lamynus_core::builder::BuilderHandle {
                name: "pave_sphere_count",
                field: "count",
                label: "Count",
                position: [center[0], center[1], center[2] + radius],
                axis: [0.0, 0.0, 1.0],
                value: count as f64,
                min: 4.0,
                max: 1024.0,
                scale: 0.5,
            });
        }
        handles
    }

    pub fn gem_pave_adjust_handle(&mut self, field: &str, delta: f64) -> Result<()> {
        let mut session = self.gem_pave.take().ok_or(Error::Missing("pave session"))?;
        let PaveKind::Sphere(params) = &mut session.kind else {
            self.gem_pave = Some(session);
            return Err(Error::Invalid("pave sphere handle"));
        };
        match field {
            "radius" if session.sphere_host.is_none() => params.radius_mm = (params.radius_mm + delta).clamp(1.0, 100.0),
            "count" => {
                let Some(current) = params.count else {
                    self.gem_pave = Some(session);
                    return Err(Error::Missing("pave sphere count"));
                };
                let next = (current as f64 + delta).round().clamp(4.0, 1024.0) as usize;
                params.count = Some(next);
            }
            _ => {
                self.gem_pave = Some(session);
                return Err(Error::Invalid("pave sphere handle field"));
            }
        }
        let limits = *self.coordinator.limits();
        let result = session.recompute(&limits);
        self.gem_pave = Some(session);
        result
    }

    /// Replace the open stone session with a stored style. The style chooses pattern,
    /// spacing, corrections and the manual count; Apply still owns the document.
    pub fn gem_pave_apply_style(&mut self, name: &str) -> Result<()> {
        self.pave_style_error = None;
        let style = self
            .pave_style_library
            .get(name)
            .cloned()
            .ok_or(Error::Missing("pave style"))?;
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("pave session"))?;
        if !matches!(session.kind, PaveKind::Stone(_)) {
            return Err(Error::Invalid("pave style needs a stone builder"));
        }
        session.kind = PaveKind::Stone(style.params);
        // A style saved from Auto carries no count; applying it to Manual keeps the
        // builder's explicit count instead of silently reverting to a region fill.
        if session.tool == PaveTool::Manual
            && let Some(quantity) = style.quantity
        {
            session.quantity = Some(quantity);
        }
        session.style_name = style.name;
        let limits = *self.coordinator.limits();
        session.recompute(&limits)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    /// Snapshot the current stone parameters under `name`. The file write is best effort:
    /// the in-memory library always keeps the style and a disk error is reported separately.
    pub fn gem_pave_save_style(&mut self, name: &str) -> Result<()> {
        let session = self
            .gem_pave
            .as_ref()
            .ok_or(Error::Missing("pave session"))?;
        let PaveKind::Stone(params) = &session.kind else {
            return Err(Error::Invalid("pave style needs a stone builder"));
        };
        let style = PaveStyle::new(name, params.clone(), session.quantity)?;
        self.pave_style_library.add_user(style)?;
        if let Some(path) = &self.pave_style_path
            && let Err(error) = self.pave_style_library.save_user(path)
        {
            self.pave_style_error = Some(error.to_string());
        }
        if let Some(session) = self.gem_pave.as_mut() {
            session.style_name = name.trim().to_owned();
        }
        Ok(())
    }

    pub fn gem_pave_set(&mut self, mut session: GemPaveSession) -> Result<()> {
        if matches!(session.tool, PaveTool::Azure | PaveTool::Prong) {
            if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
            if let Some(stamp) = &session.bottom_stamp { self.document().resolve(stamp)?; }
            for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
            super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        }
        if session.tool == PaveTool::Springs {
            if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
            for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
            super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        }
        session.recompute(self.coordinator.limits())?;
        self.spring_update_prong_preview(&mut session)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    /// Re-evaluate a persisted feature after its host surface changed (`LAMYNUS-L3-04-12-008`).
    pub fn gem_pave_refresh(&mut self) -> Result<()> {
        let mut session = self.gem_pave.clone().ok_or(Error::Missing("pave session"))?;
        let limits = *self.coordinator.limits();
        let source = session.edit.as_ref().ok_or(Error::Missing("pave feature"))?.surface;
        if session.surface != Some(source) { return Err(Error::Stale("pave surface")); }
        let (_, surface) = selected_surface(self, &[source])?;
        let entity = self.document().entities.get(&source).ok_or(Error::Stale("pave surface"))?;
        let feature = entity.extensions.get(GEM_PAVE_EXTENSION_SLOT)
            .and_then(|extension| PaveFeature::from_extension(extension).ok())
            .ok_or(Error::Stale("pave feature"))?;
        if feature.surface != source { return Err(Error::Stale("pave feature source")); }
        session.quantity = feature.quantity;
        session.attractor_source = feature.attractor_source;
        session.edge_sources = feature.edge_sources.clone();
        session.kind = PaveKind::Stone(feature.params.clone());
        session.edit = Some(feature);
        session.surface_geometry = Some(surface);
        session.surface_trim = lamynus_core::rhino_semantics::trimmed_surface_of(entity, &limits)?;
        session.surface_stamp = Some(self.document().stamp(source)?);
        let prepared = (|| -> Result<()> {
            let Some(feature) = session.edit.as_mut() else {
                return Ok(());
            };
            if let Some(source) = feature.attractor_source {
                feature.params.attractor = Some(
                    document_curve(self, source, &limits)?
                        .ok_or(Error::Stale("pave attractor source"))?,
                );
            }
            if !feature.edge_sources.is_empty() {
                let mut edges = Vec::with_capacity(feature.edge_sources.len());
                for source in &feature.edge_sources {
                    edges.push(
                        document_curve(self, *source, &limits)?
                            .ok_or(Error::Stale("pave edge source"))?,
                    );
                }
                feature.params.edge_curves = edges;
            }
            Ok(())
        })();
        prepared?;
        if let Some(feature) = &session.edit { session.kind = PaveKind::Stone(feature.params.clone()); }
        session.restore_start_sources(self)?;
        session.refresh(self.document(), &limits)?;
        self.gem_pave = Some(session);
        Ok(())
    }

    pub fn gem_pave_apply(&mut self) -> Result<()> {
        let session = self
            .gem_pave
            .clone()
            .ok_or(Error::Missing("pave session"))?;
        if let Some(stamp) = session.surface_stamp {
            self.document().resolve(&stamp)?;
        }
        if let Some(stamp) = session.bottom_stamp { self.document().resolve(&stamp)?; }
        for stamp in &session.gem_stamps { self.document().resolve(stamp)?; }
        super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        if session.surface_pick || session.bottom_pick { return Err(Error::Missing("select a pave surface")); }
        for stamp in &session.guide_stamps { self.document().resolve(stamp)?; }
        if session.start_point_pick || session.start_inputs.is_some() { return Err(Error::Missing("finish picking the pavé start and direction")); }
        if session.gem_pick { return Err(Error::Missing("finish selecting gems")); }
        let result = match session.tool {
            PaveTool::Auto | PaveTool::Manual => self.apply_pave_stones(&session),
            PaveTool::Azure => self.apply_pave_azures(&session),
            PaveTool::Prong => self.apply_pave_prongs(&session),
            PaveTool::Sphere => self.apply_pave_sphere(&session),
            PaveTool::Springs => self.apply_gem_springs(&session),
        };
        if result.is_ok() {
            self.gem_pave = None;
            self.finish_gem_command(session.tool.command());
        }
        result
    }

    fn apply_pave_stones(&mut self, session: &GemPaveSession) -> Result<()> {
        if !session.conflicts.is_empty() {
            return Err(Error::Invalid(
                "pave refresh has stations outside the surface",
            ));
        }
        let layout = session
            .layout
            .as_ref()
            .ok_or(Error::Missing("pave layout"))?;
        if layout.stations.is_empty() { return Err(Error::Missing("pave stations inside surface")); }
        if session.quantity.is_some_and(|quantity| layout.stations.len() != quantity) {
            return Err(Error::Invalid("requested pave count does not fit"));
        }
        let host = session.surface.ok_or(Error::Missing("pave surface"))?;
        let layer = self.gem_layer()?;
        let host_entity = self
            .document()
            .entities
            .get(&host)
            .ok_or(Error::Stale("pave surface"))?
            .clone();
        let existing = session
            .edit
            .as_ref()
            .map(|feature| feature.gems.clone())
            .unwrap_or_default();
        let document = self.document;
        let mut mutations = Vec::new();
        let mut gems = Vec::with_capacity(layout.stations.len());
        let mut uvs = Vec::with_capacity(layout.stations.len());
        let mut used = std::collections::BTreeSet::new();
        let mut geometry_cache = Vec::new();
        let mut controlled_recipes = Vec::new();
        let mut controlled_results = Vec::new();
        for (index, station) in layout.stations.iter().enumerate() {
            let existing_id = station
                .gem
                .map(GemId::object)
                .filter(|id| existing.iter().any(|gem| gem.object() == *id))
                .or_else(|| existing.get(index).map(|id| GemId::object(*id)));
            let geometry = self.pave_child_geometry_cached(&station.spec, session.brep, &mut geometry_cache)?;
            if let Some(id) = existing_id {
                used.insert(id);
                let source = self.document().stamp(id)?;
                let control_owner = self.document().history.owner(id).and_then(|owner|
                    self.document().history.recipes.get(&owner).filter(|recipe|
                        recipe.command == lamynus_core::gem_placement::GEM_CONTROL_HISTORY_COMMAND));
                if control_owner.is_some() && !session.pave_refreshed {
                    return Err(Error::Unsupported("rebuilding Pavé with controlled gems requires Refresh"));
                }
                if let Some(recipe) = control_owner {
                    if recipe.state != lamynus_core::history::EvaluationState::Clean || recipe.policy.lock {
                        return Err(Error::Stale("Gem Control History"));
                    }
                    for input in &recipe.inputs { self.document().resolve(&input.source)?; }
                    let mut updated = recipe.clone();
                    updated.revision = updated.revision.checked_add(2).ok_or(Error::Overflow("Gem Control History revision"))?;
                    let result = lamynus_core::result::PublishedResult {
                        operation: recipe.command.clone(),
                        geometry_revision: source.geometry_revision.checked_add(2).ok_or(Error::Overflow("pave child revision"))?,
                        geometry_snapshot: geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                        conversion: lamynus_core::result::ConversionReport::identity(geometry.kind()), recipe: Some(recipe.id),
                        status: lamynus_core::result::ResultStatus::Current,
                    };
                    controlled_recipes.push(Box::new(updated));
                    controlled_results.push((id, result));
                }
                let mut record = gem_record_in(self.document(), id)
                    .unwrap_or_else(|| GemRecord::new(station.spec.clone()));
                record.spec = station.spec.clone();
                record.asset = station.spec.asset_key();
                let extensions = {
                    let entity = self
                        .document()
                        .entities
                        .get(&id)
                        .ok_or(Error::Stale("pave child"))?;
                    let mut extensions = entity.extensions.clone();
                    extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                    if let Some(extension) = extensions.get(PAVE_FRAME_SLOT) {
                        let mut frame = PaveGemFrame::from_extension(extension)?;
                        if frame.surface == host {
                            if session.pave_refreshed {
                                if control_owner.is_some() {
                                    let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("pave surface"))?;
                                    let base = lamynus_core::gem_pave::pave_surface_frame(surface, station.uv,
                                        session.surface_trim.as_ref().is_some_and(|trim| trim.reversed) ^ layout.params.flip,
                                        self.coordinator.limits())?;
                                    frame.local = relative_to_rigid_frame(base, station.transform)?;
                                }
                                frame.recorded = station.transform;
                                extensions.insert(PAVE_FRAME_SLOT.to_owned(), frame.to_extension()?);
                            } else {
                                extensions.remove(PAVE_FRAME_SLOT);
                            }
                        }
                    }
                    extensions
                };
                mutations.push(Mutation::Geometry { source, geometry });
                mutations.push(Mutation::Placement {
                    source,
                    placement: station.transform,
                });
                mutations.push(Mutation::Extensions { source, extensions });
                gems.push(GemId(id));
            } else {
                let mut record = GemRecord::new(station.spec.clone());
                let mut entity = Entity::new(
                    format!(
                        "{} {}",
                        station.spec.shape.label(),
                        station.spec.cut.label()
                    ),
                    geometry,
                    layer,
                );
                record.gem_id = GemId(entity.id);
                entity.placement = station.transform;
                entity
                    .extensions
                    .insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                gems.push(record.gem_id);
                mutations.push(Mutation::Insert { document, entity });
            }
            uvs.push(station.uv);
        }
        for id in existing.iter().filter(|id| !used.contains(&id.object())) {
            let source = self.document().stamp(id.object())?;
            mutations.push(Mutation::Delete { source });
        }
        let mut feature = PaveFeature::new(host, layout.params.clone());
        feature.quantity = session.quantity;
        feature.attractor_source = session.attractor_source;
        feature.edge_sources = session.edge_sources.clone();
        feature.seed_sources = session.gems.clone();
        feature.gems = gems;
        feature.uvs = uvs;
        let source = self.document().stamp(host)?;
        let mut extensions = host_entity.extensions.clone();
        extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), feature.to_extension()?);
        mutations.push(Mutation::Extensions { source, extensions });
        if !controlled_recipes.is_empty() {
            mutations.push(Mutation::HistoryUpdate { document, expected_revision: self.document().revision,
                recipes: controlled_recipes, published: controlled_results });
        }
        self.commit_gem(session.tool.title(), mutations)
    }

    fn apply_pave_azures(&mut self, session: &GemPaveSession) -> Result<()> {
        let plan = session
            .azures
            .as_ref()
            .ok_or(Error::Missing("azure plan"))?;
        let layer = self.document().current_layer;
        self.ensure_layer_writable(layer)?;
        let document = self.document;
        let mut mutations = Vec::new();
        if plan.azures.len() != session.azure_bodies.len() { return Err(Error::Stale("azure preview")); }
        for (index, body) in session.azure_bodies.iter().enumerate() {
            let entity = Entity::new(format!("Azure {:02}", index + 1), Geometry::Mesh(body.clone()), layer);
            mutations.push(Mutation::Insert { document, entity });
        }
        self.commit_gem("Pavé Azure", mutations)
    }

    fn apply_pave_prongs(&mut self, session: &GemPaveSession) -> Result<()> {
        let plan = session
            .prongs
            .as_ref()
            .ok_or(Error::Missing("prong plan"))?;
        let layer = self.document().current_layer;
        self.ensure_layer_writable(layer)?;
        let document = self.document;
        let mut mutations = Vec::new();
        if plan.prongs.len() != session.prong_bodies.len() { return Err(Error::Stale("pave prong preview")); }
        for (index, (body, site)) in session.prong_bodies.iter().zip(&plan.prongs).enumerate() {
            let mut entity = Entity::new(format!("Pavé Prong {:03}", index + 1), Geometry::Mesh(body.clone()), layer);
            let reference_gems = site.gems.iter().map(|gem| self.document().entities.get(&gem.object())
                .map(|entity| entity.placement).ok_or(Error::Stale("pave prong source gem"))).collect::<Result<Vec<_>>>()?;
            let instances = site.gems.iter().map(|gem| session.gems.iter().position(|id| *id == gem.object())
                .and_then(|index| session.gem_instances.get(index)).ok_or(Error::Stale("pave prong instance")))
                .collect::<Result<Vec<_>>>()?;
            let source_specs = site.gems.iter().map(|gem| {
                let entity = self.document().entities.get(&gem.object()).ok_or(Error::Stale("pave prong source gem"))?;
                super::gem_placement::guide_gem_source(self, entity)?.map(|(record, _)| record.spec)
                    .ok_or(Error::Stale("pave prong source gem"))
            }).collect::<Result<Vec<_>>>()?;
            let axis_length = site.normal.iter().map(|value| value * value).sum::<f64>().sqrt();
            if !axis_length.is_finite() || axis_length <= 1e-12 { return Err(Error::Invalid("pave prong axis")); }
            let base_offset_mm = body.vertices.iter().map(|point| (0..3)
                .map(|axis| (point[axis] - site.position[axis]) * site.normal[axis] / axis_length).sum::<f64>())
                .fold(f64::INFINITY, f64::min);
            let source = lamynus_core::gem_pave::PaveProngSource { site: site.clone(), params: plan.params.clone(), surface: session.surface,
                reference_gems, reference_specs: instances.iter().map(|instance| instance.spec.clone()).collect(),
                source_specs, reference_instances: instances.iter().map(|instance| instance.placement).collect(),
                base_offset_mm: Some(base_offset_mm), reference_body: Some(entity.placement) };
            entity.extensions.insert(lamynus_core::model::GEM_PAVE_PRONG_SLOT.to_owned(), source.to_extension()?);
            let output = entity.id;
            mutations.push(Mutation::Insert { document, entity });
            if self.history_record {
                use lamynus_core::{geometry::Unit, history::{Recipe, ReplayEnvironment}, request::{Selection, SourceBinding}};
                let mut inputs = site.gems.iter().map(|gem| Ok(SourceBinding { role: "gem".to_owned(),
                    source: self.document().stamp(gem.object())?, selection: Selection::Whole })).collect::<Result<Vec<_>>>()?;
                if let Some(surface) = session.surface {
                    inputs.push(SourceBinding { role: "surface".to_owned(), source: self.document().stamp(surface)?, selection: Selection::Whole });
                }
                let recipe = Recipe::new(document, lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND, inputs, vec![output], ReplayEnvironment {
                    command_version: 1, solver: "lamynus".to_owned(), solver_version: "1".to_owned(), schema_version: 1,
                    length_unit: Unit::Millimeter, frame: Transform::identity(), tolerance: self.document().effective_tolerance()?,
                });
                mutations.push(Mutation::History { document, expected_revision: self.document().revision,
                    recipe: Box::new(recipe), published: Vec::new() });
            }
        }
        self.commit_gem("Pavé Prongs", mutations)
    }

    fn apply_pave_sphere(&mut self, session: &GemPaveSession) -> Result<()> {
        let gems = session
            .sphere
            .as_ref()
            .ok_or(Error::Missing("pave sphere"))?;
        let layer = self.gem_layer()?;
        let document = self.document;
        let mut mutations = Vec::new();
        let mut geometry_cache = Vec::new();
        for instance in gems {
            let geometry = self.pave_child_geometry_cached(&instance.spec, session.brep, &mut geometry_cache)?;
            let mut record = GemRecord::new(instance.spec.clone());
            let mut entity = Entity::new(
                format!(
                    "{} {}",
                    instance.spec.shape.label(),
                    instance.spec.cut.label()
                ),
                geometry,
                layer,
            );
            record.gem_id = GemId(entity.id);
            entity.placement = instance.placement;
            entity
                .extensions
                .insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
            mutations.push(Mutation::Insert { document, entity });
        }
        self.commit_gem("Pavé Sphere", mutations)
    }

    fn apply_gem_springs(&mut self, session: &GemPaveSession) -> Result<()> {
        let result = (|| -> Result<()> {
        let gems = session
            .springs
            .as_ref()
            .ok_or(Error::Missing("spring layout"))?;
        if gems.len() != session.gems.len() {
            return Err(Error::Invalid("spring gem count"));
        }
        let mut mutations = Vec::new();
        let mut geometry_cache = Vec::new();
        #[cfg(feature = "occt-brep")]
        let mut guards = Vec::new();
        #[cfg(feature = "occt-brep")]
        let mut proofs = Vec::new();
        let mut linked_changes = false;
        let layer = if session.spring_added.is_empty() { None } else { self.gem_layer()? };
        let mut pave_owners = std::collections::BTreeSet::new();
        let mut pave_frames = std::collections::BTreeMap::new();
        let mut removed_prongs = std::collections::BTreeSet::new();
        for id in &session.spring_removed {
            let owners = spring_gem_pave_owners(self, *id)?;
            if session.spring_removed_pave_owners.get(id) != Some(&owners) {
                return Err(Error::Stale("spring gem Pavé ownership"));
            }
            pave_owners.extend(owners);
            let prongs = spring_removal_prongs(self, *id)?;
            if session.spring_removed_prongs.get(id) != Some(&prongs) {
                return Err(Error::Stale("spring gem Pavé prongs"));
            }
            removed_prongs.extend(prongs);
            let stamp = session.gem_stamps.iter().find(|stamp| stamp.object == *id)
                .ok_or(Error::Stale("removed spring gem"))?;
            let entity = self.document().resolve(stamp)?;
            self.ensure_layer_writable(entity.attributes.layer)?;
            mutations.push(Mutation::Delete { source: *stamp });
        }
        mutations.extend(removed_prongs.into_iter().map(|source| Mutation::Delete { source }));
        if let Some(source) = session.surface_stamp {
            let owner = self.document().resolve(&source)?;
            if let Some(extension) = owner.extensions.get(GEM_PAVE_EXTENSION_SLOT) {
                let feature = PaveFeature::from_extension(extension)?;
                if feature.surface != source.object { return Err(Error::Invalid("spring Pavé recipe owner")); }
                if feature.gems.iter().any(|gem| session.gems.contains(&gem.object())
                    && !session.spring_added.contains(&gem.object())) {
                    pave_owners.insert(source);
                }
            }
        }
        for source in pave_owners {
            let owner = self.document().resolve(&source)?;
            self.ensure_layer_writable(owner.attributes.layer)?;
            let mut extensions = owner.extensions.clone();
            let mut feature = PaveFeature::from_extension(extensions.get(GEM_PAVE_EXTENSION_SLOT)
                .ok_or(Error::Stale("spring Pavé recipe"))?)?;
            if feature.quantity.is_some_and(|quantity| quantity != feature.gems.len()) {
                return Err(Error::Invalid("spring Pavé quantity"));
            }
            if Some(source.object) == session.surface {
                let surface = session.surface_geometry.as_ref().ok_or(Error::Missing("spring surface"))?;
                for (gem, uv) in feature.gems.iter().zip(&mut feature.uvs) {
                    if let Some(index) = session.gems.iter().position(|id| *id == gem.object()) {
                        let point = gems[index].placement.point([0., 0., 0.])?;
                        let projected = lamynus_core::curve_surface_ops::closest_point_on_surface(
                            surface, point, self.coordinator.limits())?;
                        if projected.distance <= self.document().effective_tolerance()?.absolute_mm {
                            if let Some(trim) = &session.surface_trim
                                && lamynus_core::rhino_semantics::classify_trim_uv(trim, projected.parameters)? != Some(true) {
                                return Err(Error::Invalid("spring gem outside trimmed surface"));
                            }
                            *uv = projected.parameters;
                            let entity = self.document().entities.get(&gem.object()).ok_or(Error::Stale("pave gem"))?;
                            let prior_owner = entity.extensions.get(PAVE_FRAME_SLOT)
                                .map(PaveGemFrame::from_extension).transpose()?.map(|frame| frame.surface);
                            if prior_owner.is_none_or(|id| id == source.object) {
                                let reversed = session.surface_trim.as_ref().is_some_and(|trim| trim.reversed);
                                let base = lamynus_core::gem_pave::pave_surface_frame(surface, *uv, reversed, self.coordinator.limits())?;
                                let recorded = gems[index].placement;
                                pave_frames.insert(gem.object(), PaveGemFrame { surface: source.object,
                                    local: relative_to_rigid_frame(base, recorded)?, recorded });
                            }
                        }
                    }
                }
            }
            let retained: Vec<_> = feature.gems.into_iter().zip(feature.uvs)
                .filter(|(gem, _)| !session.spring_removed.contains(&gem.object())).collect();
            if retained.is_empty() {
                extensions.remove(GEM_PAVE_EXTENSION_SLOT);
            } else {
                (feature.gems, feature.uvs) = retained.into_iter().unzip();
                if feature.quantity.is_some() { feature.quantity = Some(feature.gems.len()); }
                extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), feature.to_extension()?);
            }
            if extensions != owner.extensions { mutations.push(Mutation::Extensions { source, extensions }); }
        }
        let pave_members: std::collections::BTreeSet<_> = self.document().entities.values()
            .filter_map(|entity| entity.extensions.get(GEM_PAVE_EXTENSION_SLOT))
            .filter_map(|extension| PaveFeature::from_extension(extension).ok())
            .flat_map(|feature| feature.gems.into_iter().map(GemId::object)).collect();
        for (id, instance) in session.gems.iter().zip(gems) {
            if session.spring_added.contains(id) {
                if self.document().entities.contains_key(id) { return Err(Error::Stale("new spring gem id")); }
                let geometry = self.pave_child_geometry_cached(&instance.spec, session.brep, &mut geometry_cache)?;
                let mut entity = Entity::new(format!("{} {}", instance.spec.shape.label(), instance.spec.cut.label()), geometry, layer);
                entity.id = *id;
                entity.placement = instance.placement;
                let mut record = GemRecord::new(instance.spec.clone());
                record.gem_id = GemId(*id);
                entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                mutations.push(Mutation::Insert { document: self.document, entity });
                continue;
            }
            let entity = self
                .document()
                .entities
                .get(id)
                .ok_or(Error::Stale("spring gem"))?;
            self.ensure_layer_writable(entity.attributes.layer)?;
            let source = self.document().stamp(*id)?;
            if matches!(entity.geometry, Geometry::Instance(_)) {
                let (record, original_frame) = super::gem_placement::guide_gem_source(self, entity)?
                    .ok_or(Error::Invalid("spring needs an unambiguous gem instance"))?;
                let effective = cutter_instance_for(self, entity)?.ok_or(Error::Stale("spring gem instance"))?;
                let changed = effective.placement != instance.placement || effective.spec != instance.spec;
                if !changed { continue; }
                if pave_members.contains(id) || entity.extension(PAVE_FRAME_SLOT).is_some()
                    || self.document().history.owner(*id).is_some()
                    || self.document().history.recipes.values().any(|recipe| recipe.inputs.iter().any(|input| input.source.object == *id))
                    || !super::gem_edits::linked_setting_styles(self, record.gem_id)?.is_empty()
                    || spring_has_pave_prong(self, *id, record.gem_id)? {
                    return Err(Error::Unsupported("spring instance has dependent history or settings"));
                }
                let factor = instance.spec.length_mm / effective.spec.length_mm;
                let expected = lamynus_core::gem_placement::scale_gem_spec(&effective.spec, factor)?;
                if !spring_specs_match(&expected, &instance.spec) { return Err(Error::Unsupported("spring instance needs proportional sizing")); }
                let original_scale = (0..3).map(|row| original_frame.0[row][0].powi(2)).sum::<f64>().sqrt();
                let desired = instance.placement.compose(Transform::scale([original_scale * factor; 3])?)?;
                let delta = desired.compose(lamynus_core::top11::inverse_affine(original_frame)?)?;
                let placement = delta.compose(entity.placement)?;
                if entity.extension(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT).is_some() { linked_changes = true; }
                mutations.push(Mutation::Placement { source, placement });
                continue;
            }
            let mut record = gem_record_in(self.document(), *id)
                .unwrap_or_else(|| GemRecord::new(instance.spec.clone()));
            let size_changed = record.spec != instance.spec;
            let factor = instance.spec.length_mm / record.spec.length_mm;
            let moved = entity.placement != instance.placement;
            let changed = moved || size_changed;
            if changed && (self.document().history.owner(*id).is_some()
                || self.document().history.recipes.values().any(|recipe| recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND
                    && recipe.inputs.iter().any(|input| input.source.object == *id))) {
                return Err(Error::Unsupported("spring gem has dependent History or settings"));
            }
            let linked = entity.extensions.contains_key(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT);
            let preserved_link = if changed && linked {
                match session.surface {
                    Some(surface) => spring_surface_link(self, surface, entity, instance)?,
                    None => None,
                }
            } else { None };
            linked_changes |= changed && ((linked && preserved_link.is_none())
                || entity.extensions.contains_key(lamynus_core::model::GEM_CURVE_ROW_SLOT)
                || (pave_members.contains(id) && !pave_frames.contains_key(id)));
            let mut extensions = entity.extensions.clone();
            if size_changed {
                if !spring_specs_match(&lamynus_core::gem_placement::scale_gem_spec(&record.spec, factor)?, &instance.spec) {
                    return Err(Error::Unsupported("spring gem needs proportional resizing"));
                }
                record.spec = instance.spec.clone();
                record.asset = instance.spec.asset_key();
                if let Some(carat) = &mut record.carat {
                    *carat *= factor.powi(3);
                    if !carat.is_finite() { return Err(Error::Invalid("spring gem carat")); }
                }
                extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT) {
                    let payload = super::head_commands::HeadPayload::from_extension(extension)
                        .ok_or(Error::Invalid("spring head seat payload"))?;
                    let payload = spring_scale_head_payload(payload, factor)?;
                    extensions.insert(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT.to_owned(), payload.extension()?);
                }
            }
            if let Some(link) = preserved_link {
                extensions.insert(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), link.to_extension()?);
            }
            if let Some(frame) = pave_frames.get(id) {
                extensions.insert(PAVE_FRAME_SLOT.to_owned(), frame.to_extension()?);
            }
            if size_changed {
                let (geometry, definition, evidence) = super::gem_placement::scaled_splop_geometry(self, &entity.geometry, factor)?;
                if definition.is_some() { return Err(Error::Invalid("unexpected spring gem definition")); }
                #[cfg(feature = "occt-brep")]
                if let Some((guard, proof, storage)) = evidence {
                    guards.push(guard);
                    proofs.push((*id, proof, storage));
                }
                #[cfg(not(feature = "occt-brep"))]
                let _ = evidence;
                mutations.push(Mutation::Geometry { source, geometry });
            }
            if moved { mutations.push(Mutation::Placement { source, placement: instance.placement }); }
            if extensions != entity.extensions { mutations.push(Mutation::Extensions { source, extensions }); }
        }
        #[cfg(feature = "occt-brep")]
        self.spring_follow_settings(session, &mut mutations, &mut guards, &mut proofs)?;
        #[cfg(not(feature = "occt-brep"))]
        self.spring_follow_settings(session, &mut mutations)?;
        self.spring_follow_prongs(&mut mutations)?;
        #[cfg(feature = "occt-brep")]
        self.commit_gem_with_guards("Gem Springs", mutations, (!guards.is_empty()).then_some(guards.as_mut_slice()))?;
        #[cfg(not(feature = "occt-brep"))]
        self.commit_gem("Gem Springs", mutations)?;
        #[cfg(feature = "occt-brep")]
        for (id, proof, storage) in proofs {
            if let Err(error) = self.retain_published_brep_proof(id, proof, storage) {
                self.events.emit(crate::command_events::EventKind::Warn, PaveTool::Springs.command(),
                    &format!("Could not retain BRep save evidence: {error}"), None);
            }
        }
        if linked_changes {
            self.events.emit(crate::command_events::EventKind::Warn, PaveTool::Springs.command(),
                "Refreshing a linked placement or Pavé feature may restore previous stone positions or sizes", None);
        }
        Ok(())
        })();
        if result.is_err() { self.coordinator.prune_orphaned_brep_representations(); }
        result
    }

    fn spring_update_prong_preview(&self, session: &mut GemPaveSession) -> Result<()> {
        if session.tool != PaveTool::Springs { return Ok(()); }
        let mut edits = Vec::new();
        let removed: std::collections::BTreeSet<_> = session.spring_removed_prongs.values().flatten().copied().collect();
        edits.extend(removed.into_iter().map(|source| Mutation::Delete { source }));
        if let Some(gems) = &session.springs {
            for (id, gem) in session.gems.iter().zip(gems) {
                if session.spring_added.contains(id) { continue; }
                let entity = self.document().entities.get(id).ok_or(Error::Stale("spring gem"))?;
                if matches!(entity.geometry, Geometry::Instance(_)) { continue; }
                let stamp = self.document().stamp(*id)?;
                if entity.placement != gem.placement {
                    edits.push(Mutation::Placement { source: stamp, placement: gem.placement });
                }
                let mut record = gem_record_in(self.document(), *id).ok_or(Error::Stale("spring gem record"))?;
                if record.spec != gem.spec {
                    record.spec = gem.spec.clone();
                    let mut extensions = entity.extensions.clone();
                    extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension()?);
                    edits.push(Mutation::Extensions { source: stamp, extensions });
                }
            }
        }
        let stone_edits = edits.len();
        self.spring_follow_prongs(&mut edits)?;
        let preview: Vec<_> = edits.into_iter().skip(stone_edits).filter_map(|edit| match edit {
            Mutation::Placement { source, placement } => Some((source, placement, None)),
            Mutation::GeometryPlacement { source, geometry: Geometry::Mesh(mesh), placement } =>
                Some((source, placement, Some(std::sync::Arc::new(mesh)))),
            _ => None,
        }).collect();
        let settings = self.spring_plan_settings(session)?;
        if session.spring_prong_preview.iter().map(|(stamp, _, _)| stamp.object)
            .ne(preview.iter().map(|(stamp, _, _)| stamp.object))
            || session.spring_setting_preview.iter().map(|(_, stamp, _)| stamp.object)
                .ne(settings.iter().map(|(_, stamp, _)| stamp.object)) {
            session.spring_visibility_id = uuid::Uuid::new_v4();
        }
        session.spring_prong_preview = preview;
        session.spring_setting_preview = settings;
        Ok(())
    }

    fn spring_plan_settings(&self, session: &GemPaveSession) -> Result<Vec<(ObjectId, SourceStamp, Transform)>> {
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        let Some(gems) = &session.springs else { return Ok(out) };
        for (id, preview) in session.gems.iter().zip(gems) {
            if session.spring_added.contains(id) { continue; }
            let entity = self.document().entities.get(id).ok_or(Error::Stale("spring gem"))?;
            if matches!(entity.geometry, Geometry::Instance(_)) { continue; }
            let record = gem_record_in(self.document(), *id).ok_or(Error::Stale("spring gem record"))?;
            let settings = super::gem_edits::linked_setting_styles(self, record.gem_id)?;
            if settings.is_empty() {
                if entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT).is_some() {
                    return Err(Error::Stale("spring head seat association"));
                }
                continue;
            }
            let size_changed = preview.spec != record.spec;
            if !size_changed && preview.placement == entity.placement { continue; }
            let target = if size_changed {
                let factor = preview.spec.length_mm / record.spec.length_mm;
                if !spring_specs_match(&lamynus_core::gem_placement::scale_gem_spec(&record.spec, factor)?, &preview.spec) {
                    return Err(Error::Unsupported("spring gem needs proportional resizing"));
                }
                if settings.iter().any(|setting| !matches!(setting.kind, "Bezel" | "Scallop" | "Head" | "Prong")) {
                    return Err(Error::Unsupported("resizing spring gems with this setting"));
                }
                for setting in &settings {
                    for id in &setting.objects {
                        let body = self.document().entities.get(id).ok_or(Error::Stale("spring setting"))?;
                        match setting.kind {
                            "Bezel" => { spring_scaled_bezel_payload(body, factor)?; }
                            "Scallop" => { spring_scaled_scallop_payload(body, factor)?; }
                            "Head" => { spring_scaled_head_payload(body, factor)?; }
                            "Prong" => { spring_scaled_prong_payload(body, factor)?; }
                            _ => unreachable!(),
                        }
                    }
                }
                preview.placement.compose(Transform::scale([factor; 3])?)?
            } else { preview.placement };
            if let Some(extension) = entity.extension(lamynus_core::model::SETTINGS_HEAD_SEAT_SLOT) {
                let seat = super::head_commands::HeadPayload::from_extension(extension).ok_or(Error::Invalid("spring head seat"))?;
                if seat.seat_count == 0 || seat.gem_id != format!("gem:{}", record.gem_id.object())
                    || !settings.iter().any(|setting| setting.kind == "Head" && setting.feature_id == seat.feature_id) {
                    return Err(Error::Stale("spring head seat association"));
                }
            }
            let stamp = self.document().stamp(*id)?;
            for item in super::gem_placement::follow_or_flow_settings_at(self, stamp, entity.placement,
                target, &settings, &record, entity, self.coordinator.limits())? {
                if !seen.insert(item.1.object) { return Err(Error::Unsupported("setting shared by spring gems")); }
                out.push(item);
            }
        }
        Ok(out)
    }

    fn spring_follow_settings(&self, session: &GemPaveSession, mutations: &mut Vec<Mutation>,
        #[cfg(feature = "occt-brep")] guards: &mut Vec<lamynus_core::transaction::ExternalMemoryReservation>,
        #[cfg(feature = "occt-brep")] proofs: &mut Vec<(ObjectId, lamynus_kernel::brep::TopologyAttestation, lamynus_core::transaction::ExternalMemoryReservation)>) -> Result<()> {
        let planned = self.spring_plan_settings(session)?;
        if planned != session.spring_setting_preview { return Err(Error::Stale("spring linked setting preview")); }
        for (gem, stamp, mut placement) in planned {
            let body = self.document().resolve(&stamp)?;
            let index = session.gems.iter().position(|id| *id == gem).ok_or(Error::Stale("spring setting gem"))?;
            let preview = session.springs.as_ref().and_then(|gems| gems.get(index)).ok_or(Error::Stale("spring setting preview"))?;
            let record = gem_record_in(self.document(), gem).ok_or(Error::Stale("spring setting gem"))?;
            if preview.spec != record.spec && body.extension(lamynus_core::model::SETTINGS_PRONG_SLOT).is_some() {
                let factor = preview.spec.length_mm / record.spec.length_mm;
                let payload = spring_scaled_prong_payload(body, factor)?;
                let (geometry, definition, evidence) = super::gem_placement::scaled_splop_geometry(self, &body.geometry, factor)?;
                if definition.is_some() { return Err(Error::Invalid("unexpected spring prong definition")); }
                #[cfg(feature = "occt-brep")]
                if let Some((guard, proof, storage)) = evidence {
                    guards.push(guard);
                    proofs.push((stamp.object, proof, storage));
                }
                #[cfg(not(feature = "occt-brep"))]
                let _ = evidence;
                placement = placement.compose(Transform::scale([1. / factor; 3])?)?;
                let mut extensions = body.extensions.clone();
                extensions.insert(lamynus_core::model::SETTINGS_PRONG_SLOT.to_owned(), payload.extension()?);
                mutations.push(Mutation::Geometry { source: stamp, geometry });
                mutations.push(Mutation::Extensions { source: stamp, extensions });
            }
            if preview.spec != record.spec && body.extension(lamynus_core::model::SETTINGS_BEZEL_SLOT).is_some() {
                let payload = spring_scaled_bezel_payload(body, preview.spec.length_mm / record.spec.length_mm)?;
                let mut extensions = body.extensions.clone();
                extensions.insert(lamynus_core::model::SETTINGS_BEZEL_SLOT.to_owned(), payload.extension()?);
                mutations.push(Mutation::Extensions { source: stamp, extensions });
            }
            if preview.spec != record.spec && body.extension(lamynus_core::model::SETTINGS_SCALLOP_SLOT).is_some() {
                let payload = spring_scaled_scallop_payload(body, preview.spec.length_mm / record.spec.length_mm)?;
                let mut extensions = body.extensions.clone();
                extensions.insert(lamynus_core::model::SETTINGS_SCALLOP_SLOT.to_owned(), payload.extension()?);
                mutations.push(Mutation::Extensions { source: stamp, extensions });
            }
            if preview.spec != record.spec && body.extension(lamynus_core::model::SETTINGS_HEAD_SLOT).is_some() {
                let payload = spring_scaled_head_payload(body, preview.spec.length_mm / record.spec.length_mm)?;
                let mut extensions = body.extensions.clone();
                extensions.insert(lamynus_core::model::SETTINGS_HEAD_SLOT.to_owned(), payload.extension()?);
                mutations.push(Mutation::Extensions { source: stamp, extensions });
            }
            if body.extension(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT).is_some() {
                let entity = self.document().entities.get(&gem).ok_or(Error::Stale("spring setting gem"))?;
                let record = gem_record_in(self.document(), gem).ok_or(Error::Stale("spring setting gem"))?;
                let gem_placement = session.gems.iter().position(|id| *id == gem)
                    .and_then(|index| session.springs.as_ref().and_then(|gems| gems.get(index)))
                    .ok_or(Error::Stale("spring setting preview"))?.placement;
                let revision = entity.geometry_revision.checked_add(1).ok_or(Error::Overflow("spring gem revision"))?;
                let extension = super::gem_edits::flow_imported_bezel_extension(body, record.gem_id, gem_placement, revision, placement)?;
                let mut extensions = body.extensions.clone();
                extensions.insert(lamynus_core::model::IMPORTED_BEZEL_STYLE_SLOT.to_owned(), extension);
                mutations.push(Mutation::Extensions { source: stamp, extensions });
            }
            mutations.push(Mutation::Placement { source: stamp, placement });
        }
        Ok(())
    }

    /// Keep existing Pavé prongs attached when Springs edits their source gems.
    fn spring_follow_prongs(&self, mutations: &mut Vec<Mutation>) -> Result<()> {
        use lamynus_core::{history::EvaluationState, result::{ConversionReport, PublishedResult, ResultStatus}};
        let document = self.document();
        let gem_edits = mutations.as_slice();
        let mut prong_edits = Vec::new();
        let mut recipes = Vec::new();
        let mut published = Vec::new();
        for body in document.entities.values() {
            if gem_edits.iter().any(|edit| matches!(edit, Mutation::Delete { source } if source.object == body.id)) { continue; }
            let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) else { continue };
            let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
            let affected = source.site.gems.iter().any(|gem| gem_edits.iter().any(|edit| match edit {
                Mutation::Placement { source, .. } | Mutation::Geometry { source, .. }
                | Mutation::Extensions { source, .. } => source.object == gem.object(),
                _ => false,
            }));
            if !affected { continue; }
            if !matches!(body.geometry, Geometry::Mesh(_)) { return Err(Error::Invalid("Pavé prong body")); }
            self.ensure_layer_writable(body.attributes.layer)?;
            let mut current = Vec::new();
            let mut proposed = Vec::new();
            let mut specs = Vec::new();
            let mut proposed_specs = Vec::new();
            for (index, gem) in source.site.gems.iter().enumerate() {
                let entity = document.entities.get(&gem.object()).ok_or(Error::Stale("Pavé prong gem"))?;
                let (record, _) = super::gem_placement::guide_gem_source(self, entity)?.ok_or(Error::Stale("Pavé prong gem"))?;
                let effective = cutter_instance_for(self, entity)?.ok_or(Error::Stale("Pavé prong gem"))?;
                let reference = source.reference_gems.get(index).ok_or(Error::Stale("Pavé prong reference"))?;
                let reference_instance = source.reference_instances.get(index).ok_or(Error::Stale("Pavé prong reference"))?;
                let source_spec = source.source_specs.get(index).ok_or(Error::Stale("Pavé prong specification"))?;
                let reference_spec = source.reference_specs.get(index).ok_or(Error::Stale("Pavé prong specification"))?;
                let frame = entity.placement.compose(lamynus_core::top11::inverse_affine(*reference)?)?.compose(*reference_instance)?;
                let length = record.spec.length_mm * reference_spec.length_mm / source_spec.length_mm;
                if (effective.spec.length_mm - length).abs() > length.max(1.) * 1e-8
                    || (0..3).any(|i| (0..4).any(|j| (frame.0[i][j] - effective.placement.0[i][j]).abs() > 1e-8)) {
                    return Err(Error::Stale("Pavé prong gem geometry changed"));
                }
                current.push(entity.placement);
                proposed.push(gem_edits.iter().find_map(|edit| match edit {
                    Mutation::Placement { source, placement } if source.object == gem.object() => Some(*placement),
                    _ => None,
                }).unwrap_or(entity.placement));
                let new_record = gem_edits.iter().find_map(|edit| match edit {
                    Mutation::Extensions { source, extensions } if source.object == gem.object() =>
                        extensions.get(GEM_EXTENSION_SLOT),
                    _ => None,
                }).map(|extension| GemRecord::from_json(&extension.payload)).transpose()?;
                let new_spec = new_record.map(|record| record.spec).unwrap_or_else(|| record.spec.clone());
                specs.push(record.spec);
                proposed_specs.push(new_spec);
            }
            let expected = source.followed_placement_with_specs(&current, &specs)?;
            if (0..3).any(|i| (0..4).any(|j| (expected.0[i][j] - body.placement.0[i][j]).abs() > 1e-8)) {
                return Err(Error::Stale("Pavé prong placement"));
            }
            let placement = source.followed_placement_with_specs(&proposed, &proposed_specs)?;
            let geometry = if source.surface.is_some() {
                Some(Geometry::Mesh(super::gem_edits::control_prong_surface_mesh_with_specs(self, body, &source, &proposed, Some(&proposed_specs))?))
            } else { source.center_body_with_specs(&proposed_specs)?.map(Geometry::Mesh) };
            let stamp = document.stamp(body.id)?;
            if let Some(geometry) = &geometry {
                prong_edits.push(Mutation::GeometryPlacement { source: stamp, geometry: geometry.clone(), placement });
            } else {
                prong_edits.push(Mutation::Placement { source: stamp, placement });
            }
            if let Some(owner) = document.history.owner(body.id) {
                let mut recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("Pavé prong History"))?.clone();
                if recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND
                    || recipe.state != EvaluationState::Clean || recipe.policy.lock {
                    return Err(Error::Unsupported("Pavé prong History owner"));
                }
                for input in &mut recipe.inputs {
                    input.source = document.stamp(input.source.object)?;
                    let changes = gem_edits.iter().filter(|edit| match edit {
                        Mutation::Placement { source, .. } | Mutation::Geometry { source, .. } => source.object == input.source.object,
                        _ => false,
                    }).count() as u64;
                    input.source.geometry_revision = input.source.geometry_revision.checked_add(changes).ok_or(Error::Overflow("spring gem revision"))?;
                    if gem_edits.iter().any(|edit| matches!(edit, Mutation::Extensions { source, .. } if source.object == input.source.object)) {
                        input.source.attributes_revision = input.source.attributes_revision.checked_add(1).ok_or(Error::Overflow("spring gem attributes revision"))?;
                    }
                }
                recipe.revision = recipe.revision.checked_add(1).ok_or(Error::Overflow("Pavé prong History revision"))?;
                let geometry = geometry.unwrap_or_else(|| body.geometry.clone());
                published.push((body.id, PublishedResult { operation: recipe.command.clone(),
                    geometry_revision: body.geometry_revision.checked_add(1).ok_or(Error::Overflow("Pavé prong revision"))?,
                    geometry_snapshot: geometry.clone(), source_stamps: recipe.inputs.iter().map(|input| input.source).collect(),
                    conversion: ConversionReport::identity(geometry.kind()), recipe: Some(recipe.id), status: ResultStatus::Current }));
                recipes.push(Box::new(recipe));
            }
        }
        mutations.extend(prong_edits);
        if !recipes.is_empty() {
            mutations.push(Mutation::HistoryUpdate { document: document.id, expected_revision: document.revision, recipes, published });
        }
        Ok(())
    }

    fn pave_child_geometry(&self, spec: &GemSpec, brep: bool) -> Result<Geometry> {
        let mesh = build_mesh(spec)?;
        if !mesh.closed {
            return Err(Error::Invalid("pave gem mesh open"));
        }
        self.gem_geometry(mesh, brep)
    }

    fn pave_child_geometry_cached(&self, spec: &GemSpec, brep: bool,
        cache: &mut Vec<(GemSpec, Geometry)>) -> Result<Geometry> {
        if brep && let Some((_, geometry)) = cache.iter().find(|(key, _)| key == spec) {
            return Ok(geometry.clone());
        }
        let geometry = self.pave_child_geometry(spec, brep)?;
        if matches!(geometry, Geometry::Brep(_)) { cache.push((spec.clone(), geometry.clone())); }
        Ok(geometry)
    }

    pub fn gem_pave_prompt(&self) -> Option<String> {
        self.gem_pave.as_ref().map(GemPaveSession::prompt)
    }

    /// The open builder owns the command line: `key=value` options, Apply/Enter or Cancel/Esc.
    pub fn gem_pave_text(&mut self, text: &str) -> Option<Result<()>> {
        let mut session = self.gem_pave.as_ref()?.clone();
        if text.trim().trim_start_matches('_').eq_ignore_ascii_case("refresh") {
            return Some(self.gem_pave_refresh());
        }
        if session.tool == PaveTool::Auto {
            match text.trim().trim_start_matches('_').to_ascii_lowercase().as_str() {
                "seedgems" => return Some(self.pave_request_inputs(PaveStart::SeedGems)),
                "attractorcurve" => return Some(self.pave_request_inputs(PaveStart::Curve)),
                "edgecurves" => return Some(self.pave_request_inputs(PaveStart::Edges)),
                _ => {}
            }
        }
        if session.start_inputs.is_some() && (text.trim().is_empty() || text.eq_ignore_ascii_case("enter")) {
            return Some(self.pave_finish_inputs());
        }
        if session.gem_pick && !session.surface_pick && text.trim().is_empty() { return Some(self.gem_springs_finish_gems()); }
        let mut apply = false;
        let mut cancel = false;
        let mut options = false;
        let outcome: Result<()> = (|| {
            let tokens: Vec<&str> = text.split_whitespace().collect();
            if tokens.is_empty() {
                apply = true;
            }
            for token in tokens {
                let lower = token.trim().to_ascii_lowercase();
                if matches!(lower.as_str(), "apply" | "enter" | "commit") {
                    apply = true;
                    continue;
                }
                if matches!(lower.as_str(), "cancel" | "esc" | "abort") {
                    cancel = true;
                    continue;
                }
                if lower.trim_start_matches('_') == "surface"
                    && matches!(session.tool, PaveTool::Auto | PaveTool::Manual | PaveTool::Springs)
                {
                    session.surface_pick = true;
                    continue;
                }
                if lower.trim_start_matches('_') == "gems" && session.tool == PaveTool::Springs {
                    return self.gem_springs_request_gems();
                }
                if matches!(lower.as_str(), "undo" | "undolast" | "undo_last")
                    && session.tool == PaveTool::Springs
                {
                    return self.gem_springs_undo_last();
                }
                if lower == "reset" {
                    session = reset_session(&session, self.coordinator.limits())?;
                    options = true;
                    continue;
                }
                let Some((key, value)) = parse_pair(&lower) else {
                    return Err(Error::Invalid("pave option"));
                };
                options = true;
                let number = || -> Result<f64> {
                    value
                        .parse::<f64>()
                        .map_err(|_| Error::Invalid("pave number"))
                };
                let flag = value == "on" || value == "yes" || value == "true";
                match &mut session.kind {
                    PaveKind::Stone(params) => match key {
                        "pattern" => {
                            params.pattern = match value {
                                "hex" => PavePattern::Hex,
                                "square" => PavePattern::Square,
                                "tri" => PavePattern::Tri,
                                "hexpent" | "hex_pent" => PavePattern::HexPent,
                                "alldirections" | "all" => PavePattern::AllDirections,
                                "hexr" | "hexreverse" => PavePattern::HexReverse,
                                _ => return Err(Error::Invalid("pave pattern")),
                            }
                        }
                        "start" => {
                            params.start = match value {
                                "base" | "basedirection" => PaveStart::BaseDirection,
                                "curve" => PaveStart::Curve,
                                "edges" => PaveStart::Edges,
                                "seeds" | "seedgems" => PaveStart::SeedGems,
                                _ => return Err(Error::Invalid("pave start")),
                            }
                        }
                        "spacing" => params.spacing_mm = number()?,
                        "minspacing" => params.min_spacing_mm = number()?,
                        "base" => params.base_size_mm = number()?,
                        "min" => params.min_size_mm = number()?,
                        "max" => params.max_size_mm = number()?,
                        "margin" => params.margin_mm = number()?,
                        "border" => params.border_mm = number()?,
                        "angle" => params.angle_deg = number()?,
                        "flip" => params.flip = flag,
                        "taper" => params.taper = number()?,
                        "equalize" => params.equalize = number()?,
                        "perturb" => params.perturb = number()?,
                        "strength" => params.relax_strength = number()?,
                        "relax" => params.relax_iterations = number()?.max(0.0) as u32,
                        "pre" => params.pre = correction(value)?,
                        "post" => params.post = correction(value)?,
                        "count" => {
                            let count = number()?;
                            if !count.is_finite() || count < 0.0 || count.fract() != 0.0
                                || count > lamynus_core::gem_pave::MAX_PAVE_GEMS as f64 {
                                return Err(Error::Invalid("pave count"));
                            }
                            session.quantity = (count > 0.0).then_some(count as usize);
                        }
                        "startuv" | "startpoint" => {
                            let (u, v) =
                                value.split_once(',').ok_or(Error::Invalid("pave start uv"))?;
                            params.start_uv = [
                                u.parse::<f64>().map_err(|_| Error::Invalid("pave start uv"))?,
                                v.parse::<f64>().map_err(|_| Error::Invalid("pave start uv"))?,
                            ];
                            params.start = PaveStart::BaseDirection;
                        }
                        "addsize" if session.tool == PaveTool::Manual => {
                            let (size_str, qty) = match value.split_once(':') {
                                Some((s, q)) => (
                                    s,
                                    Some(q.parse::<usize>().map_err(|_| Error::Invalid("pave count"))?),
                                ),
                                None => (value, None),
                            };
                            let size_mm = size_str
                                .parse::<f64>()
                                .map_err(|_| Error::Invalid("pave size"))?;
                            if !size_mm.is_finite() || !(0.3..=15.0).contains(&size_mm) {
                                return Err(Error::Invalid("pave size"));
                            }
                            session.manual_sizes.push(ManualPaveSizeEntry { size_mm, quantity: qty });
                        }
                        "seed" => {
                            let (u, v) =
                                value.split_once(',').ok_or(Error::Invalid("pave seed"))?;
                            params.seeds.push([
                                u.parse::<f64>().map_err(|_| Error::Invalid("pave seed"))?,
                                v.parse::<f64>().map_err(|_| Error::Invalid("pave seed"))?,
                            ]);
                        }
                        _ => return Err(Error::Invalid("pave option")),
                    },
                    PaveKind::Azure(params) => match key {
                        "hex" => params.hexagonal = flag,
                        "angle" => params.angle_deg = number()?,
                        "depth" => params.azure_depth_mm = number()?,
                        "size" => params.azure_size_percent = number()?,
                        "through" => params.through_hole_percent = number()?,
                        "seat" => params.seat_angle_deg = number()?,
                        "minspacing" => params.min_spacing_mm = number()?,
                        "scale" => params.scale = number()?,
                        _ => return Err(Error::Invalid("azure option")),
                    },
                    PaveKind::Prong(params) => match key {
                        "fillet" => params.fillet = number()?,
                        "height" => params.height_mm = number()?,
                        "drop" => params.drop_mm = number()?,
                        "taper" => params.taper = number()?,
                        "scale" => params.scale = number()?,
                        "shared" => params.shared_size_mm = number()?,
                        "unshared" => params.unshared_size_mm = number()?,
                        "centermin" => params.center_min_mm = number()?,
                        "centermax" => params.center_max_mm = number()?,
                        "touch" => params.touch_fraction = number()?,
                        _ => return Err(Error::Invalid("prong option")),
                    },
                    PaveKind::Sphere(params) => match key {
                        "radius" => params.radius_mm = number()?,
                        "count" => {
                            let count = number()?;
                            params.count = (count > 0.0).then_some(count as usize);
                        }
                        "x" => params.x = number()?.max(0.0) as u32,
                        "t" => params.t = number()?.max(0.0) as u32,
                        "removal" => {
                            params.removal = match value {
                                "none" => lamynus_core::gem_pave::RemovalPattern::None,
                                "a" | "patterna" => lamynus_core::gem_pave::RemovalPattern::PatternA,
                                "b" | "patternb" => lamynus_core::gem_pave::RemovalPattern::PatternB,
                                _ => return Err(Error::Invalid("pave removal")),
                            }
                        }
                        "size" | "gemsize" => {
                            let size = number()?;
                            let ratio = if params.spec.length_mm > 0.0 {
                                params.spec.depth_mm() / params.spec.length_mm
                            } else {
                                0.62
                            };
                            params.spec = lamynus_core::gem::GemSpec::round(size, (size * ratio).max(0.1))?;
                            params.min_size_mm = params.min_size_mm.min(size);
                        }
                        "min" => params.min_size_mm = number()?,
                        "relax" | "relaxamount" => params.relax_amount = number()?.max(0.0) as u32,
                        "strength" => params.relax_strength = number()?,
                        _ => return Err(Error::Invalid("sphere option")),
                    },
                    PaveKind::Spring(params) => match key {
                        "spacing" => params.spacing_mm = number()?,
                        "minspacing" => params.min_spacing_mm = number()?,
                        "iterations" => params.iterations = number()?.max(0.0) as u32,
                        "strength" => params.strength = number()?,
                        "resize" => params.resize = number()?,
                        _ => return Err(Error::Invalid("spring option")),
                    },
                }
            }
            if cancel {
                return Ok(());
            }
            if options {
                self.gem_pave_set(session)?;
            } else {
                self.gem_pave = Some(session);
            }
            if apply {
                self.gem_pave_apply()?;
            }
            Ok(())
        })();
        if outcome.is_ok() && cancel {
            self.gem_pave_cancel();
        }
        Some(outcome)
    }

    pub fn gem_pave_world_preview(&self) -> Vec<(GemMesh, Transform)> {
        self.gem_pave
            .as_ref()
            .map(GemPaveSession::world_preview)
            .unwrap_or_default()
    }

    pub(crate) fn gem_pave_shared_world_preview(&self) -> &[(std::sync::Arc<GemMesh>, Transform)] {
        self.gem_pave.as_ref().map(GemPaveSession::shared_world_preview).unwrap_or_default()
    }

    pub(crate) fn gem_springs_preview_delta(&self, id: ObjectId, preview: &GemInstance) -> Result<Transform> {
        let session = self.gem_pave.as_ref().ok_or(Error::Missing("spring session"))?;
        if let Some(stamp) = &session.surface_stamp { self.document().resolve(stamp)?; }
        let stamp = session.gem_stamps.iter().find(|stamp| stamp.object == id)
            .ok_or(Error::Stale("spring gem"))?;
        let entity = self.document().resolve(stamp)?;
        super::gem_placement::check_object_pattern_definitions(self.document(), &session.gem_definitions)?;
        let (record, frame) = super::gem_placement::guide_gem_source(self, entity)?
            .ok_or(Error::Invalid("spring needs a gem"))?;
        let factor = preview.spec.length_mm / record.spec.length_mm;
        preview.placement.compose(Transform::scale([factor; 3])?)?
            .compose(lamynus_core::top11::inverse_affine(frame)?)
    }

    pub fn gem_pave_world_framework(&self) -> Vec<[Point3; 2]> {
        self.gem_pave
            .as_ref()
            .and_then(|session| session.layout.as_ref())
            .map(pave_framework)
            .unwrap_or_default()
    }

    pub fn gem_pave_world_curves(&self) -> Vec<Vec<Point3>> {
        let Some(session) = &self.gem_pave else {
            return Vec::new();
        };
        if let Some(plan) = &session.azures {
            let mut out = Vec::new();
            for azure in &plan.azures {
                out.extend([
                    azure.top.clone(),
                    azure.through.clone(),
                    azure.bottom.clone(),
                    azure.seat.clone(),
                ]);
            }
            return out;
        }
        Vec::new()
    }
}

fn spring_has_pave_prong(controller: &Controller, id: ObjectId, gem: GemId) -> Result<bool> {
    for body in controller.document().entities.values() {
        if let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) {
            let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
            if source.site.gems.iter().any(|source| *source == gem || source.object() == id) { return Ok(true); }
        }
    }
    Ok(false)
}

fn spring_removal_prongs(controller: &Controller, id: ObjectId) -> Result<Vec<SourceStamp>> {
    let document = controller.document();
    let record = gem_record_in(document, id).ok_or(Error::Stale("spring gem record"))?;
    let mut prongs = Vec::new();
    for body in document.entities.values() {
        let Some(extension) = body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT) else { continue };
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(extension)?;
        if !source.site.gems.iter().any(|gem| *gem == record.gem_id || gem.object() == id) { continue; }
        controller.ensure_layer_writable(body.attributes.layer)?;
        if document.history.recipes.values().any(|recipe| recipe.inputs.iter().any(|input| input.source.object == body.id)) {
            return Err(Error::Unsupported("removing a spring prong with dependent History"));
        }
        if let Some(owner) = document.history.owner(body.id) {
            let recipe = document.history.recipes.get(&owner).ok_or(Error::Stale("Pavé prong History"))?;
            if recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND || recipe.policy.lock
                || recipe.outputs.as_slice() != [body.id] {
                return Err(Error::Unsupported("removing a spring prong with incompatible History"));
            }
        }
        prongs.push(document.stamp(body.id)?);
    }
    prongs.sort_unstable();
    Ok(prongs)
}

fn spring_gem_pave_owners(controller: &Controller, id: ObjectId) -> Result<Vec<SourceStamp>> {
    let document = controller.document();
    let entity = document.entities.get(&id).ok_or(Error::Stale("spring gem"))?;
    if entity.extensions.contains_key(lamynus_core::model::GEM_CURVE_ROW_SLOT) {
        return Err(Error::Unsupported("removing a linked spring gem requires updating its placement recipe"));
    }
    let record = gem_record_in(document, id).ok_or(Error::Stale("spring gem record"))?;
    if document.history.owner(id).is_some()
        || document.history.recipes.values().any(|recipe| recipe.command != lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND
            && recipe.inputs.iter().any(|input| input.source.object == id))
        || !super::gem_edits::linked_setting_styles(controller, record.gem_id)?.is_empty() {
        return Err(Error::Unsupported("removing a spring gem with dependent settings or History"));
    }
    if let Some(extension) = entity.extension(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT) {
        let link = lamynus_core::gem_placement::PlacementLink::from_extension(extension)?;
        if link.gem != record.gem_id || !matches!(link.source, lamynus_core::gem_placement::PlacementSource::Surface { .. }) {
            return Err(Error::Unsupported("removing a linked spring gem requires updating its placement recipe"));
        }
    }
    let mut owners = Vec::new();
    for owner in document.entities.values().filter(|owner| owner.extensions.contains_key(GEM_PAVE_EXTENSION_SLOT)) {
        let extension = &owner.extensions[GEM_PAVE_EXTENSION_SLOT];
        let feature = PaveFeature::from_extension(extension)
            .map_err(|_| Error::Invalid("cannot verify spring gem against Pavé recipe"))?;
        if feature.gems.iter().any(|gem| gem.object() == id) {
            if feature.surface != owner.id || !matches!(owner.geometry, Geometry::Surface(_)) {
                return Err(Error::Invalid("spring Pavé recipe owner"));
            }
            owners.push(document.stamp(owner.id)?);
        }
    }
    owners.sort_unstable();
    Ok(owners)
}

fn spring_scaled_bezel_payload(entity: &Entity, factor: f64) -> Result<super::head_commands::BezelPayload> {
    let mut payload = entity.extension(lamynus_core::model::SETTINGS_BEZEL_SLOT)
        .and_then(super::head_commands::BezelPayload::from_extension)
        .ok_or(Error::Invalid("spring bezel payload"))?;
    let p = &mut payload.params;
    p.height_mm *= factor;
    p.top_mm *= factor;
    p.base_mm *= factor;
    p.dome_mm *= factor;
    p.seat_depth_mm *= factor;
    p.seat_length_mm *= factor;
    p.placement_mm *= factor;
    p.chamfer_x_mm *= factor;
    p.chamfer_z_mm *= factor;
    p.finger_rail.size_mm *= factor;
    p.finger_rail.offset_mm *= factor;
    p.finger_rail.height_mm *= factor;
    p.validate()?;
    Ok(payload)
}

fn spring_scaled_scallop_payload(entity: &Entity, factor: f64) -> Result<super::head_commands::ScallopPayload> {
    let mut payload = entity.extension(lamynus_core::model::SETTINGS_SCALLOP_SLOT)
        .and_then(super::head_commands::ScallopPayload::from_extension)
        .ok_or(Error::Invalid("spring scallop payload"))?;
    let p = &mut payload.params;
    p.offset_mm *= factor;
    p.depth_mm *= factor;
    if let Some(dims) = &mut p.dims {
        dims.height_mm *= factor;
        dims.length_mm *= factor;
        dims.cutter_length_mm *= factor;
        dims.x_inside_mm *= factor;
        dims.x_outside_mm *= factor;
        dims.y_inside_mm *= factor;
        dims.y_outside_mm *= factor;
        dims.x_offset_mm *= factor;
        dims.y_offset_mm *= factor;
        dims.z_offset_mm *= factor;
    }
    p.validate()?;
    Ok(payload)
}

fn spring_scaled_head_payload(entity: &Entity, factor: f64) -> Result<super::head_commands::HeadPayload> {
    let payload = entity.extension(lamynus_core::model::SETTINGS_HEAD_SLOT)
        .and_then(super::head_commands::HeadPayload::from_extension)
        .ok_or(Error::Invalid("spring head payload"))?;
    spring_scale_head_payload(payload, factor)
}

fn spring_scale_head_payload(mut payload: super::head_commands::HeadPayload, factor: f64) -> Result<super::head_commands::HeadPayload> {
    if payload.seat_count != 0 && payload.seat_params.as_ref().is_none_or(|seat| seat.count != payload.seat_count) {
        return Err(Error::Unsupported("resizing spring head without seat parameters"));
    }
    payload.seat_cut_removed_mm3 *= factor.powi(3);
    if !payload.seat_cut_removed_mm3.is_finite() { return Err(Error::Invalid("spring head seat volume")); }
    let p = &mut payload.params;
    p.height_above_girdle_mm *= factor;
    p.head_drop_mm *= factor;
    p.prong_size_mm *= factor;
    p.rail_drop_mm *= factor;
    p.rail_step_mm *= factor;
    p.rail_x_offset_mm *= factor;
    p.rail_size_mm *= factor;
    p.half_bezel.thickness_mm *= factor;
    p.half_bezel.height_mm *= factor;
    p.validate()?;
    if let Some(seat) = &mut payload.seat_params {
        seat.depth_mm *= factor;
        seat.offset_mm *= factor;
        seat.validate()?;
    }
    Ok(payload)
}

fn spring_scaled_prong_payload(entity: &Entity, factor: f64) -> Result<super::settings_commands::ProngPayload> {
    if !matches!(entity.geometry, Geometry::Mesh(_) | Geometry::Brep(_)) {
        return Err(Error::Unsupported("resizing spring prong source"));
    }
    #[cfg(not(feature = "occt-brep"))]
    if matches!(entity.geometry, Geometry::Brep(_)) { return Err(Error::Unsupported("resizing B-rep spring prong requires OCCT")); }
    let mut payload = entity.extension(lamynus_core::model::SETTINGS_PRONG_SLOT)
        .and_then(super::settings_commands::ProngPayload::from_extension)
        .ok_or(Error::Invalid("spring prong payload"))?;
    super::gem_edits::placed_prong_site(entity, payload.site.clone())?;
    for value in &mut payload.site.frame.origin { *value *= factor; }
    for value in &mut payload.site.anchor_center { *value *= factor; }
    payload.site.diameter_mm *= factor;
    payload.site.height_mm *= factor;
    payload.site.placement_radius_mm *= factor;
    let p = &mut payload.params;
    p.large_diameter_mm *= factor;
    p.small_diameter_mm *= factor;
    p.large_height_mm *= factor;
    p.small_height_mm *= factor;
    p.drop_mm *= factor;
    if let Some(spacing) = &mut p.spacing_mm { *spacing *= factor; }
    p.validate()?;
    Ok(payload)
}

fn spring_specs_match(a: &GemSpec, b: &GemSpec) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.);
    a.shape == b.shape && a.cut == b.cut && a.facet_count == b.facet_count && a.pavilion_rows == b.pavilion_rows
        && near(a.length_mm, b.length_mm) && near(a.width_mm, b.width_mm) && near(a.girdle_mm, b.girdle_mm)
        && near(a.crown_height_mm, b.crown_height_mm) && near(a.pavilion_depth_mm, b.pavilion_depth_mm)
        && near(a.crown_angle_deg, b.crown_angle_deg) && near(a.bulge, b.bulge) && near(a.corner_mm, b.corner_mm)
        && match (&a.profile, &b.profile) {
            (None, None) => true,
            (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(a[0], b[0]) && near(a[1], b[1])),
            _ => false,
        }
}

/// Retain an independent surface link when the spring result can be expressed
/// by its UV and rotation. Otherwise the caller keeps the existing warning.
fn spring_surface_link(controller: &Controller, surface_id: ObjectId, entity: &Entity,
    instance: &GemInstance) -> Result<Option<lamynus_core::gem_placement::PlacementLink>> {
    use lamynus_core::gem_placement::{LinkState, PlacementLink, PlacementSource};
    let Some(extension) = entity.extension(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT) else { return Ok(None) };
    let link = PlacementLink::from_extension(extension)?;
    let Some(record) = gem_record_in(controller.document(), entity.id) else { return Ok(None) };
    if link.gem != record.gem_id || link.source != (PlacementSource::Surface { id: surface_id }) || link.state != LinkState::Active
        || link.surface_face.is_some() || link.surface_deformed
        || entity.extension(lamynus_core::model::GEM_CURVE_ROW_SLOT).is_some() {
        return Ok(None);
    }
    let source = controller.document().entities.get(&surface_id).ok_or(Error::Stale("spring surface link"))?;
    if source.geometry_revision != link.source_revision { return Ok(None); }
    if entity.placement == instance.placement { return Ok(Some(link)); }
    let Geometry::Surface(surface) = &source.geometry else { return Ok(None) };
    let limits = controller.coordinator.limits();
    let Geometry::Surface(surface) = lamynus_core::top11::bake_geometry(&Geometry::Surface(surface.clone()), source.placement, limits)?
        else { return Err(Error::Invalid("spring surface link")); };
    let point = instance.placement.point([0.; 3])?;
    let projection = lamynus_core::curve_surface_ops::closest_point_on_surface(&surface, point, limits)?;
    let tolerance = controller.document().effective_tolerance()?.absolute_mm;
    if projection.distance > tolerance { return Ok(None); }
    let flipped = link.surface_flipped;
    let mut updated = link.with_uv(projection.parameters)?.with_surface_frame(0., flipped)?;
    updated.x_offset_mm = 0.; updated.y_offset_mm = 0.; updated.z_offset_mm = 0.;
    let Some(baseline) = super::gem_placement::station_for_surface_link(controller, &updated, &instance.spec)? else { return Ok(None) };
    let reversed = lamynus_core::rhino_semantics::trimmed_surface_of(source, limits)?.is_some_and(|trim| trim.reversed);
    let angle = super::gem_placement::follow_frame_delta(baseline.transform, instance.placement)
        * if reversed ^ updated.surface_flipped { -1. } else { 1. };
    updated = updated.with_surface_frame(angle, flipped)?;
    let Some(replayed) = super::gem_placement::station_for_surface_link(controller, &updated, &instance.spec)? else { return Ok(None) };
    if (0..3).any(|i| (0..4).any(|j| (replayed.transform.0[i][j] - instance.placement.0[i][j]).abs()
        > if j == 3 { tolerance } else { 1e-8 })) { return Ok(None); }
    Ok(Some(updated))
}

#[cfg(test)]
mod spring_removal_tests {
    use super::*;
    use lamynus_core::model::Document;

    #[test]
    fn apply_rechecks_pave_membership_added_after_preview() {
        let limits = Limits::default();
        let surface = lamynus_core::surface_kernel::plane([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 12., 12., &limits).unwrap();
        let source = Entity::new("surface", Geometry::Surface(surface.clone()), None);
        let source_id = source.id;
        let spec = GemSpec::round(2., 1.3).unwrap();
        let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
        gem.placement = Transform::translation([3., 4., 0.]);
        let gem_id = gem.id;
        let mut record = GemRecord::new(spec.clone());
        record.gem_id = GemId(gem_id);
        gem.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension().unwrap());
        let mut document = Document::with_template_tolerance("springs");
        document.entities.insert(source_id, source);
        document.entities.insert(gem_id, gem);
        let mut controller = Controller::new(document, limits).unwrap();
        controller.select_objects(&[source_id, gem_id]).unwrap();
        controller.dispatch(PaveTool::Springs.command(), super::super::InvocationOrigin::Cmd).unwrap();
        controller.gem_springs_remove(gem_id).unwrap();

        let mut owner = Entity::new("other surface", Geometry::Surface(surface), None);
        let mut feature = PaveFeature::new(owner.id, PaveParams::new(spec).unwrap());
        feature.gems.push(GemId(gem_id));
        feature.uvs.push([0.25, 1. / 3.]);
        owner.extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), feature.to_extension().unwrap());
        controller.commit_entity("test", "add Pavé recipe", owner).unwrap();
        let before = controller.document().clone();
        let undo = controller.coordinator().undo_len();
        assert!(controller.submit("").is_err());
        assert_eq!(controller.document(), &before);
        assert_eq!(controller.coordinator().undo_len(), undo);
        assert!(controller.gem_pave_session().unwrap().spring_removed.contains(&gem_id));
    }
}

fn correction(value: &str) -> Result<PaveCorrection> {
    match value {
        "normal" => Ok(PaveCorrection::Normal),
        "basic" => Ok(PaveCorrection::Basic),
        "grow" => Ok(PaveCorrection::Grow),
        "shrink" => Ok(PaveCorrection::Shrink),
        _ => Err(Error::Invalid("pave correction")),
    }
}

/// Reset every parameter of an open builder while keeping its host selection.
pub fn reset_session(session: &GemPaveSession, limits: &Limits) -> Result<GemPaveSession> {
    let mut session = session.clone();
    session.quantity = None;
    session.start_point_pick = false;
    session.start_inputs = None;
    session.direction_origin = None;
    if session.tool == PaveTool::Auto {
        session.gems.clear();
        session.gem_instances.clear();
        session.gem_stamps.clear();
        session.gem_definitions.clear();
        session.guide_stamps.clear();
        session.attractor_source = None;
        session.edge_sources.clear();
    }
    session.kind = match &session.kind {
        PaveKind::Stone(params) => PaveKind::Stone(PaveParams::new(params.spec.clone())?),
        PaveKind::Azure(_) => PaveKind::Azure(AzureParams::new()?),
        PaveKind::Prong(_) => PaveKind::Prong(ProngParams::new()?),
        PaveKind::Sphere(params) => {
            let mut defaults = SphereParams::new(params.spec.clone())?;
            if let Some((_, radius)) = session.sphere_host { defaults.radius_mm = radius; }
            session.surface_pick = false;
            PaveKind::Sphere(defaults)
        }
        PaveKind::Spring(_) => PaveKind::Spring(SpringParams::new()?),
    };
    if session.tool == PaveTool::Manual {
        let base_size = match &session.kind {
            PaveKind::Stone(params) => params.base_size_mm,
            _ => 1.5,
        };
        session.manual_sizes = vec![ManualPaveSizeEntry {
            size_mm: base_size,
            quantity: None,
        }];
    }
    if let (PaveKind::Stone(params), Some(surface)) = (&mut session.kind, &session.surface_geometry) {
        params.start_uv = surface_domain_center(surface);
    }
    if matches!(session.kind, PaveKind::Spring(_)) {
        if let Some(initial) = session.spring_initial.clone() {
            session.restore_spring_snapshot(initial);
        }
        session.spring_undo.clear();
    }
    session.recompute(limits)?;
    Ok(session)
}
