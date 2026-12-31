// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix 9 style-sheet archive framing and typed user-data entries.
//!
//! Values are kept as their encoded bytes so unknown builder fields and NURBS
//! data survive a read/write cycle without being interpreted as gem attributes.

use lamynus_core::{budget::Limits, geometry::{NurbsCurve, NurbsSurface}, Error, Result};
use serde::{Deserialize, Serialize};

const CHUNK: u32 = 0x4000_8000;
const HEADER_LEN: usize = 52;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleEntry {
    pub name: String,
    pub value_type: u32,
    pub value: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixStyle {
    pub entries: Vec<StyleEntry>,
}

/// Mode values observed in the Matrix 9 factory Bezel style folders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixBezelMode { Bezel, UnderBezel, GalleryRail }

/// Bezel Builder values stored in a Matrix 9 style sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixBezelParameters {
    pub gem_size: f64,
    pub bezel_type: i32,
    pub height: f64,
    pub angle: f64,
    pub top_thickness: f64,
    pub base_thickness: f64,
    pub chamfer_x: f64,
    pub chamfer_z: f64,
    pub dome_height: f64,
    pub seat_depth: f64,
    pub seat_length: f64,
    pub seat_angle: f64,
    pub placement: f64,
    /// Matrix stores scale as a percentage.
    pub scale_percent: f64,
    pub boolean: bool,
    pub edge_curve: Option<NurbsCurve>,
    /// The gallery-rail section and derived profile/outline curves, when present.
    pub gallery_profile_curve: Option<NurbsCurve>,
    pub bezel_profile_curve: Option<NurbsCurve>,
    pub top_outer_curve: Option<NurbsCurve>,
    pub bottom_outer_curve: Option<NurbsCurve>,
}

/// Native Prong section intermediates for the one-gem large-prong branch.
/// This is not the final NURBS surface or an applied setting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixProngSection {
    pub top_radius_mm: f64,
    pub bottom_radius_mm: f64,
    pub drop_mm: f64,
    pub height_above_girdle_mm: f64,
    pub cap_height_mm: f64,
    pub total_height_mm: f64,
}

impl MatrixProngSection {
    /// Reconstruct the local rational surface control net traced in the native
    /// section constructor. Placement and source-dependent radius selection
    /// occur elsewhere and are deliberately not inferred here.
    pub fn local_surface(self, limits: &Limits) -> Result<NurbsSurface> {
        let r = self.top_radius_mm;
        let bottom = self.bottom_radius_mm;
        let cap = self.cap_height_mm;
        let total = self.total_height_mm;
        let shoulder = total - cap;
        if [r, bottom, cap, total, shoulder, self.drop_mm, self.height_above_girdle_mm].iter().any(|value| !value.is_finite())
            || r <= 0.0 || bottom <= 0.0 || cap < 0.0 || shoulder <= 0.0
            || self.drop_mm < 0.0 || self.height_above_girdle_mm < 0.0
            || (total - self.drop_mm - self.height_above_girdle_mm).abs() > total.abs().max(1.0) * 1e-10 {
            return Err(Error::Invalid("Matrix prong surface section"));
        }
        let extended = bottom + (r - bottom) * total / shoulder;
        let profile = [(0., 0.), (bottom * 0.5, 0.), (bottom, 0.),
            ((r + bottom) * 0.5, shoulder * 0.5), (r, shoulder),
            (extended, total), (r - cap, total), ((r - cap) * 0.5, total), (0., total)];
        if profile.iter().any(|(radius, height)| !radius.is_finite() || !height.is_finite() || *radius < 0.0) {
            return Err(Error::Invalid("Matrix prong surface profile"));
        }
        let ring = [(-1., 0.), (-1., -1.), (0., -1.), (1., -1.), (1., 0.),
            (1., 1.), (0., 1.), (-1., 1.), (-1., 0.)];
        let q = 0.7071067811;
        let mut poles = Vec::with_capacity(81);
        let mut weights = Vec::with_capacity(81);
        for (u, (x, y)) in ring.into_iter().enumerate() {
            for (v, (radius, height)) in profile.into_iter().enumerate() {
                poles.push([x * radius, y * radius, height]);
                weights.push(if u % 2 == 1 && v == 5 { 0.5 }
                    else if u % 2 == 1 || v == 5 { q } else { 1.0 });
            }
        }
        let knots = vec![0., 0., 0., 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1., 1., 1.];
        let surface = NurbsSurface { degree: [2, 2], size: [9, 9], poles, weights,
            knots: [knots.clone(), knots], domain: [[0., 1.], [0., 1.]], periodic: [false, false], reversed: false };
        surface.validate(limits)?;
        Ok(surface)
    }

    /// Sample the reconstructed local surface into a closed Lamynus-owned mesh.
    /// The girdle plane is local Z=0; this is a derived approximation, not B-rep source.
    pub fn sampled_mesh(self, limits: &Limits) -> Result<lamynus_core::geometry::Mesh> {
        const PROFILE_STEPS: usize = 32;
        const SIDES: usize = 32;
        let max_vertices = (PROFILE_STEPS + 1) * SIDES;
        let conservative_bytes = max_vertices.checked_mul(192).ok_or(Error::Overflow("prong sample mesh"))?;
        if max_vertices as u64 > limits.max_points || conservative_bytes as u64 > limits.max_bytes {
            return Err(Error::Budget("prong sample mesh"));
        }
        let surface = self.local_surface(limits)?;
        let mut profile = Vec::with_capacity(PROFILE_STEPS + 1);
        for step in 0..=PROFILE_STEPS {
            let point = lamynus_core::surface_kernel::evaluate(&surface, 0.5, step as f64 / PROFILE_STEPS as f64, limits)?;
            profile.push((point[0].max(0.0), point[2] - self.drop_mm));
        }
        let mesh = lamynus_core::settings::revolve_profile(&profile, SIDES)?;
        mesh.validate(limits)?;
        lamynus_core::settings::inspect_oriented_solid(&mesh)?;
        Ok(mesh)
    }
}

impl MatrixBezelParameters {
    /// Decode only modes backed by the installed Matrix 9 Bezel samples.
    pub fn mode(&self) -> Result<MatrixBezelMode> {
        match self.bezel_type {
            0 => Ok(MatrixBezelMode::Bezel),
            1 => Ok(MatrixBezelMode::UnderBezel),
            2 => Ok(MatrixBezelMode::GalleryRail),
            _ => Err(Error::Unsupported("Matrix bezel mode")),
        }
    }

    /// Mode-zero intermediate values recovered from the Matrix style consumer.
    /// These are control values, not a complete section or setting geometry.
    /// `reference_length` is supplied by the caller because its original curve
    /// and coordinate frame are not yet established.
    pub fn mode_zero_controls(&self, reference_length: f64) -> Result<MatrixBezelModeZeroControls> {
        if self.mode()? != MatrixBezelMode::Bezel {
            return Err(Error::Unsupported("Matrix bezel controls for this mode"));
        }
        let values = [reference_length, self.scale_percent, self.placement, self.height,
            self.top_thickness, self.base_thickness, self.chamfer_x, self.chamfer_z,
            self.angle, self.seat_depth, self.seat_length, self.seat_angle];
        if values.iter().any(|v| !v.is_finite()) || reference_length < 0.0 {
            return Err(Error::Invalid("Matrix bezel control values"));
        }
        let a = reference_length * (self.scale_percent / 100.0 - 1.0);
        let top = self.top_thickness.max(0.1);
        let bottom = a + top + self.height * self.angle.to_radians().tan();
        let bottom_z = self.placement + self.seat_depth - self.chamfer_z - self.height;
        let seat_angle = self.seat_angle.to_radians();
        let result = MatrixBezelModeZeroControls {
            reference: [a, self.placement],
            seat_top: [a, self.placement + self.seat_depth],
            chamfer_start: [a + self.top_thickness - self.chamfer_x, self.placement + self.seat_depth],
            chamfer_end: [a + top, self.placement + self.seat_depth - self.chamfer_z],
            seat_end: [a - self.seat_length * seat_angle.sin(), self.placement - self.seat_length * seat_angle.cos()],
            bottom_inner: [bottom - self.base_thickness, bottom_z],
            bottom_outer: [bottom, bottom_z],
        };
        if result.as_pairs().iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::Invalid("Matrix bezel control values"));
        }
        Ok(result)
    }

    /// Native mode-one control intermediates in the same local reference frame.
    /// These values alone do not describe the full Matrix solid.
    pub fn mode_one_controls(&self, reference_length: f64) -> Result<MatrixBezelModeZeroControls> {
        if self.mode()? != MatrixBezelMode::UnderBezel { return Err(Error::Unsupported("Matrix under bezel controls for this mode")); }
        let values = [reference_length, self.scale_percent, self.placement, self.height, self.top_thickness,
            self.base_thickness, self.angle, self.seat_depth, self.seat_length, self.seat_angle];
        if values.iter().any(|v| !v.is_finite()) || reference_length < 0.0 {
            return Err(Error::Invalid("Matrix bezel control values"));
        }
        let a = reference_length * (self.scale_percent / 100.0 - 1.0);
        let inner = a - self.top_thickness.max(0.1);
        let top_z = self.placement + self.seat_depth;
        let bottom = a + self.height * self.angle.to_radians().tan();
        let bottom_z = top_z - self.height;
        let angle = self.seat_angle.to_radians();
        let result = MatrixBezelModeZeroControls {
            reference: [a, self.placement], seat_top: [inner, top_z], chamfer_start: [inner, top_z],
            chamfer_end: [a, top_z],
            seat_end: [inner - self.seat_length * angle.sin(), self.placement - self.seat_length * angle.cos()],
            bottom_inner: [bottom - self.base_thickness, bottom_z], bottom_outer: [bottom, bottom_z],
        };
        if result.as_pairs().iter().flatten().any(|v| !v.is_finite()) { return Err(Error::Invalid("Matrix bezel control values")); }
        Ok(result)
    }

    /// Evaluate the recovered controls against the archive's own profile.
    /// A live builder may replace this curve when targeting a different gem.
    pub fn archived_mode_zero_controls(&self, limits: &Limits) -> Result<MatrixBezelModeZeroControls> {
        let profile = self.bezel_profile_curve.as_ref().ok_or(Error::Missing("Matrix bezel profile"))?;
        let curve = lamynus_core::geometry::Curve::Nurbs(profile.clone());
        let start = lamynus_core::curve_ops::point_at(&curve, 0.0, limits)?;
        let reference_length = start.iter().map(|coordinate| coordinate * coordinate).sum::<f64>().sqrt();
        self.mode_zero_controls(reference_length)
    }

    /// Rebuild the outer-face candidate from the archive's own Bezel curves.
    /// This preserves the archive's reference frame and does not adapt to a target gem.
    pub fn archived_mode_zero_outer_face(&self, limits: &Limits) -> Result<NurbsSurface> {
        if self.mode()? != MatrixBezelMode::Bezel { return Err(Error::Unsupported("Matrix bezel outer face for this mode")); }
        self.archived_edge_outer_face(limits)
    }

    /// Candidate archived face for the two modes that store an edge curve.
    /// Boundary agreement does not establish the target-gem mapping or full solid.
    pub fn archived_edge_outer_face(&self, limits: &Limits) -> Result<NurbsSurface> {
        if self.mode()? == MatrixBezelMode::GalleryRail { return Err(Error::Unsupported("Matrix gallery uses a different section")); }
        let edge = self.edge_curve.as_ref().ok_or(Error::Missing("Matrix bezel edge"))?;
        let profile = self.bezel_profile_curve.as_ref().ok_or(Error::Missing("Matrix bezel profile"))?;
        let top = self.top_outer_curve.as_ref().ok_or(Error::Missing("Matrix bezel top curve"))?;
        let bottom = self.bottom_outer_curve.as_ref().ok_or(Error::Missing("Matrix bezel bottom curve"))?;
        let curve = |curve: &NurbsCurve| lamynus_core::geometry::Curve::Nurbs(curve.clone());
        let start_top = lamynus_core::curve_ops::point_at(&curve(top), 0.0, limits)?;
        let start_bottom = lamynus_core::curve_ops::point_at(&curve(bottom), 0.0, limits)?;
        let tangent = lamynus_core::curve_ops::tangent_at(&curve(profile), 0.0, limits)?;
        let section = bezel_fit_section(edge, start_top, start_bottom, tangent, limits)?;
        bezel_radial_surface(&section, top, limits)
    }

    /// Make a compact recipe for Lamynus's current 16-segment sampled builder.
    /// The resulting points remain derived from the user's source style.
    pub fn sampled_round_bezel_recipe(&self, limits: &Limits) -> Result<Self> {
        if self.mode()? == MatrixBezelMode::GalleryRail || self.boolean {
            return Err(Error::Unsupported("Matrix bezel mode or Boolean"));
        }
        let edge = self.edge_curve.as_ref().ok_or(Error::Missing("Matrix bezel edge"))?;
        edge.validate(limits)?;
        if edge.periodic || edge.reversed || edge.seam.is_some()
            || edge.domain != [edge.knots[edge.degree], edge.knots[edge.poles.len()]] {
            return Err(Error::Unsupported("Matrix bezel section domain"));
        }
        let curve = lamynus_core::geometry::Curve::Nurbs(edge.clone());
        let poles = (0..=16).map(|i| lamynus_core::curve_ops::point_at(&curve, i as f64 / 16.0, limits))
            .collect::<Result<Vec<_>>>()?;
        let mut knots = vec![0.0, 0.0];
        knots.extend((1..16).map(|i| i as f64 / 16.0));
        knots.extend([1.0, 1.0]);
        let section = NurbsCurve { degree: 1, weights: vec![1.0; poles.len()], poles, knots,
            domain: [0.0, 1.0], periodic: false, reversed: false, seam: None };
        section.validate(limits)?;
        let mut recipe = self.clone();
        recipe.edge_curve = Some(section);
        recipe.gallery_profile_curve = None;
        recipe.bezel_profile_curve = None;
        recipe.top_outer_curve = None;
        recipe.bottom_outer_curve = None;
        Ok(recipe)
    }

    /// Build a sampled, closed Bezel or Under Bezel for a round gem in gem-local space.
    /// Matrix's Boolean option and non-round outlines require separate solvers.
    pub fn build_round_bezel_mesh(&self, spec: &lamynus_core::gem::GemSpec, limits: &Limits) -> Result<lamynus_core::geometry::Mesh> {
        if self.boolean { return Err(Error::Unsupported("Matrix bezel mode or Boolean")); }
        self.build_round_bezel_base(spec, limits)
    }

    /// Prepare the uncut body for the separate finger-Boolean operation.
    /// This is not a completed style result: callers must perform the cut before
    /// presenting or committing it, and retain the original Boolean parameters.
    pub fn build_round_bezel_before_finger_cut(&self, spec: &lamynus_core::gem::GemSpec, limits: &Limits) -> Result<lamynus_core::geometry::Mesh> {
        if !self.boolean { return Err(Error::Invalid("Matrix bezel Boolean is disabled")); }
        self.build_round_bezel_base(spec, limits)
    }

    fn build_round_bezel_base(&self, spec: &lamynus_core::gem::GemSpec, limits: &Limits) -> Result<lamynus_core::geometry::Mesh> {
        use lamynus_core::{gem::{GemShape, validate_profile}, geometry::{Curve, Transform}, settings::{self, head::GemGirdle}};
        spec.validate()?;
        let mode = self.mode()?;
        if mode == MatrixBezelMode::GalleryRail {
            return Err(Error::Unsupported("Matrix bezel mode or Boolean"));
        }
        if spec.shape != GemShape::Round || spec.profile.is_some() {
            return Err(Error::Unsupported("Matrix bezel currently requires a round gem"));
        }
        let radius = spec.width_mm * 0.5;
        let c = if mode == MatrixBezelMode::Bezel { self.mode_zero_controls(radius)? } else { self.mode_one_controls(radius)? };
        let edge = self.edge_curve.as_ref().ok_or(Error::Missing("Matrix bezel edge"))?;
        let to_point = |pair: [f64; 2]| [radius + pair[0], 0.0, pair[1]];
        let fitted = bezel_fit_section(edge, to_point(c.chamfer_end), to_point(c.bottom_outer), [0.,1.,0.], limits)?;
        let curve = Curve::Nurbs(fitted);
        let mut section = if mode == MatrixBezelMode::Bezel {
            vec![c.reference, c.seat_top, c.chamfer_start, c.chamfer_end]
        } else {
            vec![c.seat_top, c.chamfer_end]
        };
        for index in 1..=16 {
            let p = lamynus_core::curve_ops::point_at(&curve, index as f64 / 16.0, limits)?;
            section.push([p[0].hypot(p[1]) - radius, p[2]]);
        }
        section.extend([c.bottom_inner, c.seat_end]);
        section.dedup_by(|a,b| (a[0]-b[0]).hypot(a[1]-b[1]) <= 1e-9);
        if section.len() > 2 && (section[0][0]-section[section.len()-1][0]).hypot(section[0][1]-section[section.len()-1][1]) <= 1e-9 {
            section.pop();
        }
        if section.iter().any(|point| radius + point[0] <= 1e-9) { return Err(Error::Invalid("Matrix bezel inner radius")); }
        validate_profile(&section)?;
        let girdle = GemGirdle::from_spec(spec, &Transform::identity())?;
        let stations = girdle.ring_stations(lamynus_core::settings::bezel::BEZEL_STATIONS, 0.0)?;
        let pairs: Vec<_> = section.into_iter().map(|p| (p[0],p[1])).collect();
        let mesh = settings::sweep_section(&stations, &pairs, true)?;
        mesh.validate(limits)?;
        Ok(mesh)
    }
}

/// Native mode-zero control pairs; their final topology is not yet known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatrixBezelModeZeroControls {
    pub reference: [f64; 2],
    pub seat_top: [f64; 2],
    pub chamfer_start: [f64; 2],
    pub chamfer_end: [f64; 2],
    pub seat_end: [f64; 2],
    pub bottom_inner: [f64; 2],
    pub bottom_outer: [f64; 2],
}

impl MatrixBezelModeZeroControls {
    fn as_pairs(self) -> [[f64; 2]; 7] {
        [self.reference, self.seat_top, self.chamfer_start, self.chamfer_end,
            self.seat_end, self.bottom_inner, self.bottom_outer]
    }
}

/// Fit an archived edge section between two native-frame rail endpoints.
/// `outline_tangent` fixes the remaining rotation about the endpoint axis.
/// This constructs the radial-face input; it does not assemble a closed bezel.
pub fn bezel_fit_section(section: &NurbsCurve, top: [f64; 3], bottom: [f64; 3],
    outline_tangent: [f64; 3], limits: &Limits) -> Result<NurbsCurve> {
    section.validate(limits)?;
    if section.periodic || section.reversed || section.seam.is_some()
        || section.domain != [section.knots[section.degree], section.knots[section.poles.len()]] {
        return Err(Error::Unsupported("Matrix bezel section domain"));
    }
    if top.iter().chain(&bottom).chain(&outline_tangent).any(|v| !v.is_finite()) {
        return Err(Error::Invalid("bezel section frame"));
    }
    let curve = lamynus_core::geometry::Curve::Nurbs(section.clone());
    let start = lamynus_core::curve_ops::point_at(&curve, 0.0, limits)?;
    let end = lamynus_core::curve_ops::point_at(&curve, 1.0, limits)?;
    let sub = |a: [f64;3], b: [f64;3]| std::array::from_fn(|i| a[i] - b[i]);
    let dot = |a: [f64;3], b: [f64;3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let unit = |v: [f64;3]| -> Result<([f64;3], f64)> {
        let length = dot(v,v).sqrt();
        if !length.is_finite() || length <= 1e-12 { return Err(Error::Invalid("bezel section frame")); }
        Ok((v.map(|x| x / length), length))
    };
    let frame = |axis: [f64;3], hint: [f64;3]| -> Result<([[f64;3];3], f64)> {
        let (x, length) = unit(axis)?;
        let projected = sub(hint, x.map(|v| v * dot(x, hint)));
        let (y, _) = unit(projected)?;
        let z = [x[1]*y[2]-x[2]*y[1], x[2]*y[0]-x[0]*y[2], x[0]*y[1]-x[1]*y[0]];
        Ok(([x,y,z], length))
    };
    let (source, source_length) = frame(sub(end,start), [0.,0.,1.])?;
    let (target, target_length) = frame(sub(bottom,top), outline_tangent)?;
    let scale = target_length / source_length;
    if !scale.is_finite() || scale <= 0.0 { return Err(Error::Invalid("bezel section scale")); }
    let mut fitted = section.clone();
    for point in &mut fitted.poles {
        let delta = sub(*point, start);
        let local = source.map(|axis| dot(delta, axis) * scale);
        *point = std::array::from_fn(|row| top[row] + (0..3).map(|axis| target[axis][row] * local[axis]).sum::<f64>());
    }
    fitted.validate(limits)?;
    Ok(fitted)
}

/// Reconstruct the radial tensor-product surface used by the Matrix Bezel
/// consumer from a section curve and an outline curve. This surface alone is
/// not a closed bezel, and callers must supply curves in its native frame.
pub fn bezel_radial_surface(section: &NurbsCurve, outline: &NurbsCurve, limits: &Limits) -> Result<NurbsSurface> {
    section.validate(limits)?;
    outline.validate(limits)?;
    if [section, outline].iter().any(|curve| curve.periodic || curve.reversed || curve.seam.is_some()
        || curve.domain != [curve.knots[curve.degree], curve.knots[curve.poles.len()]]) {
        return Err(Error::Unsupported("Matrix bezel curve domain"));
    }
    let count = section.poles.len().checked_mul(outline.poles.len()).ok_or(Error::Overflow("bezel surface poles"))?;
    if count as u64 > limits.max_points { return Err(Error::Budget("bezel surface poles")); }
    let bytes = count.checked_mul(std::mem::size_of::<[f64; 3]>() + std::mem::size_of::<f64>())
        .ok_or(Error::Overflow("bezel surface storage"))?;
    if bytes as u64 > limits.max_bytes { return Err(Error::Budget("bezel surface storage")); }
    let reference_radius = section.poles[0][0].hypot(section.poles[0][1]);
    if !reference_radius.is_finite() || reference_radius <= 1e-12 { return Err(Error::Invalid("bezel section reference radius")); }
    let mut poles = Vec::new();
    let mut weights = Vec::new();
    poles.try_reserve_exact(count).map_err(|_| Error::Budget("bezel surface poles"))?;
    weights.try_reserve_exact(count).map_err(|_| Error::Budget("bezel surface weights"))?;
    for (i, point) in section.poles.iter().enumerate() {
        let factor = point[0].hypot(point[1]) / reference_radius;
        for (j, outline_point) in outline.poles.iter().enumerate() {
            poles.push([outline_point[0] * factor, outline_point[1] * factor, point[2]]);
            weights.push(section.weights[i] * outline.weights[j]);
        }
    }
    let surface = NurbsSurface { degree: [section.degree, outline.degree],
        size: [section.poles.len(), outline.poles.len()], poles, weights,
        knots: [section.knots.clone(), outline.knots.clone()], domain: [section.domain, outline.domain],
        periodic: [false, false], reversed: false };
    surface.validate(limits)?;
    Ok(surface)
}

fn word(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = data.get(offset..offset.checked_add(4).ok_or(Error::Overflow("style offset"))?)
        .ok_or(Error::Invalid("truncated Matrix style"))?;
    Ok(u32::from_le_bytes(bytes.try_into().expect("four bytes")))
}

fn real(data: &[u8], offset: usize) -> Result<f64> {
    let bytes = data.get(offset..offset.checked_add(8).ok_or(Error::Overflow("style offset"))?)
        .ok_or(Error::Invalid("truncated Matrix style"))?;
    Ok(f64::from_le_bytes(bytes.try_into().expect("eight bytes")))
}

fn checked_end(start: usize, size: usize, end: usize) -> Result<usize> {
    let next = start.checked_add(size).ok_or(Error::Overflow("style value"))?;
    if next > end { return Err(Error::Invalid("truncated Matrix style")); }
    Ok(next)
}

fn string_end(data: &[u8], start: usize, end: usize) -> Result<usize> {
    let count = word(data, start)? as usize;
    let bytes = count.checked_mul(2).ok_or(Error::Overflow("style string"))?;
    let begin = checked_end(start, 4, end)?;
    let next = checked_end(begin, bytes, end)?;
    if count > 0 && data[next - 2..next] != [0, 0] {
        return Err(Error::Invalid("Matrix style string terminator"));
    }
    Ok(next)
}

fn value_end(data: &[u8], start: usize, kind: u32, end: usize) -> Result<usize> {
    match kind {
        2 => checked_end(start, 4, end),
        3 => checked_end(start, 8, end),
        4 | 5 => checked_end(start, 24, end),
        8 => checked_end(start, 16, end),
        9 => string_end(data, start, end),
        13 | 14 => {
            let count = word(data, start)? as usize;
            let item_size = if kind == 13 { 8 } else { 24 };
            let size = count.checked_mul(item_size).ok_or(Error::Overflow("style array"))?;
            checked_end(checked_end(start, 4, end)?, size, end)
        }
        15 => {
            let header_end = checked_end(start, 73, end)?;
            if data[start] != 0x10 { return Err(Error::Unsupported("Matrix style curve version")); }
            let dimension = word(data, start + 1)? as usize;
            let rational = word(data, start + 5)? as usize;
            let order = word(data, start + 9)? as usize;
            let controls = word(data, start + 13)? as usize;
            if !(1..=3).contains(&dimension) || rational > 1 || order < 2 || controls < order {
                return Err(Error::Invalid("Matrix style curve"));
            }
            let knot_count = word(data, header_end)? as usize;
            if knot_count != controls.checked_add(order).and_then(|n| n.checked_sub(2))
                .ok_or(Error::Overflow("style curve knots"))? {
                return Err(Error::Invalid("Matrix style curve knots"));
            }
            let knots_end = checked_end(checked_end(header_end, 4, end)?,
                knot_count.checked_mul(8).ok_or(Error::Overflow("style curve knots"))?, end)?;
            let count = word(data, knots_end)? as usize;
            if count != controls { return Err(Error::Invalid("Matrix style curve points")); }
            let bytes = count.checked_mul(dimension + rational).and_then(|n| n.checked_mul(8))
                .ok_or(Error::Overflow("style curve points"))?;
            checked_end(checked_end(knots_end, 4, end)?, bytes, end)
        }
        _ => Err(Error::Unsupported("Matrix style value type")),
    }
}

impl MatrixStyle {
    /// Decode the native large-prong section arithmetic for a supported
    /// one-stone layout; missing or invalid inputs remain errors.
    pub fn single_gem_prong_section(&self) -> Result<Option<MatrixProngSection>> {
        self.prong_section_at_fraction(1.0)
    }

    /// Interpolate the stored small/large sections over the selected size range.
    /// Layout and the measured native size reference require separate validation.
    pub fn prong_section_at_fraction(&self, fraction: f64) -> Result<Option<MatrixProngSection>> {
        if self.single_gem_prong_layout()?.is_none() { return Ok(None); }
        if !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) { return Err(Error::Invalid("Matrix prong interpolation")); }
        let required = |name| self.double(name)?.ok_or(Error::Missing("Matrix prong section field"));
        let large_radius = required("ProngbaseRadiusLarge")?;
        let drop = required("ProngDrop")?;
        let large_height = required("ProngHeightLarge")?;
        let (radius, height) = if fraction == 1.0 { (large_radius, large_height) } else {
            let small_radius = required("ProngbaseRadiusSmall")?;
            let small_height = required("ProngHeightSmall")?;
            (small_radius + (large_radius - small_radius) * fraction,
             small_height + (large_height - small_height) * fraction)
        };
        let fillet = required("ProngFillet")?.clamp(0.01, 99.99);
        let taper = required("ProngTaper")?;
        let bottom = radius * (1.0 + taper / 100.0);
        let cap = radius * fillet / 100.0;
        let total = if cap > height + drop { cap + 0.01 } else { height + drop };
        if [radius, drop, height, bottom, cap, total].iter().any(|value| !value.is_finite())
            || radius <= 0.0 || bottom <= 0.0 || drop < 0.0 || height < 0.0 {
            return Err(Error::Invalid("Matrix prong section"));
        }
        Ok(Some(MatrixProngSection { top_radius_mm: radius, bottom_radius_mm: bottom,
            drop_mm: drop, height_above_girdle_mm: total - drop, cap_height_mm: cap, total_height_mm: total }))
    }

    /// Recovered type-30 layouts for one stone; other modes require separate mapping.
    /// Values are stored builder angles, not verified world-space orientations.
    pub fn single_gem_prong_layout(&self) -> Result<Option<Vec<f64>>> {
        if !self.entries.iter().any(|entry| entry.name == "StyleSheet_Prongs") { return Ok(None); }
        let middle = self.integer("ProngMiddleOption")?;
        let end = self.integer("ProngEndOption")?;
        Ok(match (middle, end) {
            (Some(1 | 5), _) => Some(vec![0., 180.]),
            (Some(2), _) => Some(vec![90., 270.]),
            (Some(3), Some(0)) => Some(vec![45., 225.]),
            (Some(3), Some(_)) => Some(vec![135., 315.]),
            (Some(4 | 6 | 8), _) | (Some(10), Some(8)) => Some(vec![45., 135., 225., 315.]),
            (Some(7), Some(0)) => Some(vec![90., 225., 315.]),
            (Some(7), Some(1)) => Some(vec![270., 45., 135.]),
            (Some(10), Some(0)) => Some(vec![0., 180.]),
            (Some(10), Some(1)) => Some(vec![30., 210.]),
            (Some(10), Some(2)) => Some(vec![60., 240.]),
            (Some(10), Some(3)) => Some(vec![90., 270.]),
            (Some(10), Some(4)) => Some(vec![120., 300.]),
            (Some(10), Some(5)) => Some(vec![150., 330.]),
            (Some(10), Some(6)) => Some(vec![0., 120., 240.]),
            (Some(10), Some(7)) => Some(vec![180., 300., 60.]),
            (Some(10), Some(9)) => Some(vec![65., 205., 245., 25.]),
            (Some(10), Some(10)) => Some(vec![335., 115., 155., 295.]),
            (Some(10), Some(11)) => Some(vec![10., 170., 190., 350.]),
            (Some(10), Some(12)) => Some(vec![0., 60., 120., 180., 240., 300.]),
            (Some(10), Some(13)) => Some(vec![30., 90., 150., 210., 270., 330.]),
            _ => None,
        })
    }

    /// Read a style archive from a bounded file without changing it.
    pub fn read_file(path: &std::path::Path, limits: &Limits) -> Result<Self> {
        let bytes = lamynus_archive::read_bounded_file(path, limits)?;
        Self::read(&bytes, limits)
    }

    /// Decode a named UTF-16 style string without changing its original payload.
    pub fn string(&self, name: &str, limits: &Limits) -> Result<Option<String>> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else { return Ok(None) };
        if entry.value_type != 9 || string_end(&entry.value, 0, entry.value.len())? != entry.value.len() {
            return Err(Error::Invalid("Matrix style string"));
        }
        let count = word(&entry.value, 0)? as usize;
        if count == 0 { return Ok(Some(String::new())); }
        if count.saturating_sub(1) > limits.max_name_bytes { return Err(Error::Budget("Matrix style string")); }
        let units = entry.value[4..entry.value.len()-2].chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect::<Vec<_>>();
        let value = String::from_utf16(&units).map_err(|_| Error::Invalid("Matrix style string UTF-16"))?;
        if value.len() > limits.max_name_bytes || value.contains('\0') { return Err(Error::Invalid("Matrix style string")); }
        Ok(Some(value))
    }

    pub fn integer(&self, name: &str) -> Result<Option<i32>> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            return Ok(None);
        };
        if entry.value_type != 2 || entry.value.len() != 4 {
            return Err(Error::Invalid("Matrix style integer"));
        }
        Ok(Some(i32::from_le_bytes(entry.value.as_slice().try_into().expect("four bytes"))))
    }

    pub fn set_integer(&mut self, name: &str, value: i32) -> Result<()> {
        let entry = self.entries.iter_mut().find(|entry| entry.name == name)
            .ok_or(Error::Missing("Matrix style field"))?;
        if entry.value_type != 2 || entry.value.len() != 4 {
            return Err(Error::Invalid("Matrix style integer"));
        }
        entry.value.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    /// Read Bezel Builder values while retaining all unrecognised archive fields.
    pub fn bezel_parameters(&self, limits: &Limits) -> Result<MatrixBezelParameters> {
        if !self.entries.iter().any(|entry| entry.name == "StyleSheet_Bezel" && entry.value_type == 9) {
            return Err(Error::Invalid("Matrix bezel style"));
        }
        let number = |name| self.double(name)?.ok_or(Error::Missing("Matrix bezel style field"));
        let boolean = self.integer("BezelDoBoolean")?.ok_or(Error::Missing("Matrix bezel style field"))?;
        if !matches!(boolean, 0 | 1) { return Err(Error::Invalid("Matrix bezel boolean")); }
        Ok(MatrixBezelParameters {
            gem_size: number("BezelGemSize")?,
            bezel_type: self.integer("BezelType")?.ok_or(Error::Missing("Matrix bezel style field"))?,
            height: number("BezelHeight")?,
            angle: number("BezelAngle")?,
            top_thickness: number("BezelTopThickness")?,
            base_thickness: number("BezelBaseThickness")?,
            chamfer_x: number("BezelChamfferX")?,
            chamfer_z: number("BezelChamfferZ")?,
            dome_height: number("BezelDomeHeight")?,
            seat_depth: number("BezelSeatDepth")?,
            seat_length: number("BezelSeatLength")?,
            seat_angle: number("BezelSeatAngle")?,
            placement: number("BezelPlacement")?,
            scale_percent: number("BezelScale")?,
            boolean: boolean != 0,
            edge_curve: self.nurbs_curve("BezelEdgeCPT", limits)?,
            gallery_profile_curve: self.nurbs_curve("GalleryProfileCPT", limits)?,
            bezel_profile_curve: self.nurbs_curve("BezelProfile", limits)?,
            top_outer_curve: self.nurbs_curve("BezelTopOuter", limits)?,
            bottom_outer_curve: self.nurbs_curve("BezelBottomOuter", limits)?,
        })
    }

    /// Replace Bezel Builder values atomically in an existing Matrix style.
    pub fn set_bezel_parameters(&mut self, params: &MatrixBezelParameters, limits: &Limits) -> Result<()> {
        let mut updated = self.clone();
        let original = updated.bezel_parameters(limits)?;
        for (name, value) in [
            ("BezelGemSize", params.gem_size),
            ("BezelHeight", params.height),
            ("BezelAngle", params.angle),
            ("BezelTopThickness", params.top_thickness),
            ("BezelBaseThickness", params.base_thickness),
            ("BezelChamfferX", params.chamfer_x),
            ("BezelChamfferZ", params.chamfer_z),
            ("BezelDomeHeight", params.dome_height),
            ("BezelSeatDepth", params.seat_depth),
            ("BezelSeatLength", params.seat_length),
            ("BezelSeatAngle", params.seat_angle),
            ("BezelPlacement", params.placement),
            ("BezelScale", params.scale_percent),
        ] {
            updated.set_double(name, value)?;
        }
        updated.set_integer("BezelType", params.bezel_type)?;
        updated.set_integer("BezelDoBoolean", i32::from(params.boolean))?;
        for (name, next, old) in [
            ("BezelEdgeCPT", &params.edge_curve, &original.edge_curve),
            ("GalleryProfileCPT", &params.gallery_profile_curve, &original.gallery_profile_curve),
            ("BezelProfile", &params.bezel_profile_curve, &original.bezel_profile_curve),
            ("BezelTopOuter", &params.top_outer_curve, &original.top_outer_curve),
            ("BezelBottomOuter", &params.bottom_outer_curve, &original.bottom_outer_curve),
        ] {
            if next != old {
                match (next, old) {
                    (Some(curve), Some(_)) => updated.set_nurbs_curve(name, curve, limits)?,
                    _ => return Err(Error::Unsupported("Matrix bezel curve field change")),
                }
            }
        }
        *self = updated;
        Ok(())
    }

    /// Decode an openNURBS v1 curve while leaving its archived bytes unchanged.
    pub fn nurbs_curve(&self, name: &str, limits: &Limits) -> Result<Option<NurbsCurve>> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            return Ok(None);
        };
        if entry.value_type != 15 || value_end(&entry.value, 0, 15, entry.value.len())? != entry.value.len() {
            return Err(Error::Invalid("Matrix style curve"));
        }
        let data = &entry.value;
        let dimension = word(data, 1)? as usize;
        let rational = word(data, 5)? != 0;
        let order = word(data, 9)? as usize;
        let count = word(data, 13)? as usize;
        let knot_count = word(data, 73)? as usize;
        if count as u64 > limits.max_points || order - 1 > limits.max_degree
            || data.len() as u64 > limits.max_bytes {
            return Err(Error::Budget("Matrix style curve"));
        }
        let mut knots = Vec::new();
        knots.try_reserve_exact(knot_count + 2).map_err(|_| Error::Budget("Matrix style knots"))?;
        for index in 0..knot_count { knots.push(real(data, 77 + index * 8)?); }
        let mut first = knots[0];
        let mut last = knots[knot_count - 1];
        if order > 2 && count >= 2 * order - 2 && count >= 6 {
            if knots[0] < knots[order - 2] {
                first -= knots[count - order + 1] - knots[count - order];
            }
            if knots[count - 1] < knots[knot_count - 1] {
                last += knots[order + 1] - knots[order];
            }
        }
        knots.insert(0, first);
        knots.push(last);
        let controls = 77 + knot_count * 8 + 4;
        let stride = dimension + usize::from(rational);
        let mut poles = Vec::new();
        let mut weights = Vec::new();
        poles.try_reserve_exact(count).map_err(|_| Error::Budget("Matrix style points"))?;
        weights.try_reserve_exact(count).map_err(|_| Error::Budget("Matrix style weights"))?;
        for index in 0..count {
            let offset = controls + index * stride * 8;
            let weight = if rational { real(data, offset + dimension * 8)? } else { 1.0 };
            if !weight.is_finite() || weight <= 0.0 {
                return Err(Error::Invalid("Matrix style curve weight"));
            }
            let mut point = [0.0; 3];
            for axis in 0..dimension { point[axis] = real(data, offset + axis * 8)? / weight; }
            poles.push(point);
            weights.push(weight);
        }
        let degree = order - 1;
        let domain = [knots[degree], knots[count]];
        let curve = NurbsCurve { degree, poles, weights, knots, domain, periodic: false, reversed: false, seam: None };
        curve.validate(limits)?;
        Ok(Some(curve))
    }

    /// Replace an existing style curve with an untrimmed, forward NURBS curve.
    pub fn set_nurbs_curve(&mut self, name: &str, curve: &NurbsCurve, limits: &Limits) -> Result<()> {
        curve.validate(limits)?;
        if curve.periodic || curve.reversed || curve.seam.is_some()
            || curve.domain != [curve.knots[curve.degree], curve.knots[curve.poles.len()]] {
            return Err(Error::Unsupported("Matrix style curve domain"));
        }
        let entry = self.entries.iter_mut().find(|entry| entry.name == name)
            .ok_or(Error::Missing("Matrix style field"))?;
        if entry.value_type != 15 || value_end(&entry.value, 0, 15, entry.value.len())? != entry.value.len() {
            return Err(Error::Invalid("Matrix style curve"));
        }
        let knot_count = curve.knots.len() - 2;
        let point_count = curve.poles.len();
        let bytes_len = 81_usize.checked_add(knot_count.checked_mul(8).ok_or(Error::Overflow("style knots"))?)
            .and_then(|size| size.checked_add(point_count.checked_mul(32)?))
            .ok_or(Error::Overflow("style curve"))?;
        if bytes_len as u64 > limits.max_bytes {
            return Err(Error::Budget("Matrix style curve"));
        }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(bytes_len).map_err(|_| Error::Budget("Matrix style curve"))?;
        bytes.push(0x10);
        let order = u32::try_from(curve.degree + 1).map_err(|_| Error::Overflow("style curve order"))?;
        let count = u32::try_from(point_count).map_err(|_| Error::Overflow("style curve points"))?;
        for value in [3_u32, 1, order, count, 0, 0] { bytes.extend_from_slice(&value.to_le_bytes()); }
        for value in [1.0_f64, 0.0, 0.0, -1.0, 0.0, 0.0] { bytes.extend_from_slice(&value.to_le_bytes()); }
        let count_knots = u32::try_from(knot_count).map_err(|_| Error::Overflow("style curve knots"))?;
        bytes.extend_from_slice(&count_knots.to_le_bytes());
        for knot in &curve.knots[1..curve.knots.len() - 1] { bytes.extend_from_slice(&knot.to_le_bytes()); }
        bytes.extend_from_slice(&count.to_le_bytes());
        for (point, weight) in curve.poles.iter().zip(&curve.weights) {
            for coordinate in point {
                let homogeneous = coordinate * weight;
                if !homogeneous.is_finite() { return Err(Error::Invalid("Matrix style curve point")); }
                bytes.extend_from_slice(&homogeneous.to_le_bytes());
            }
            bytes.extend_from_slice(&weight.to_le_bytes());
        }
        entry.value = bytes;
        Ok(())
    }

    /// Read a double field without converting unrelated Matrix value types.
    pub fn double(&self, name: &str) -> Result<Option<f64>> {
        let Some(entry) = self.entries.iter().find(|entry| entry.name == name) else {
            return Ok(None);
        };
        if entry.value_type != 3 || entry.value.len() != 8 {
            return Err(Error::Invalid("Matrix style double"));
        }
        let value = f64::from_le_bytes(entry.value.as_slice().try_into().expect("eight bytes"));
        if !value.is_finite() { return Err(Error::Invalid("Matrix style double")); }
        Ok(Some(value))
    }

    /// Update an existing double while keeping all other builder fields intact.
    pub fn set_double(&mut self, name: &str, value: f64) -> Result<()> {
        if !value.is_finite() { return Err(Error::Invalid("Matrix style double")); }
        let entry = self.entries.iter_mut().find(|entry| entry.name == name)
            .ok_or(Error::Missing("Matrix style field"))?;
        if entry.value_type != 3 || entry.value.len() != 8 {
            return Err(Error::Invalid("Matrix style double"));
        }
        entry.value.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    /// Parse a v1 Matrix style with the same four-byte chunk lengths as Rhino 5.
    pub fn read(data: &[u8], limits: &Limits) -> Result<Self> {
        if data.len() < HEADER_LEN + 8 || data.len() as u64 > limits.max_bytes {
            return Err(Error::Invalid("Matrix style size"));
        }
        if word(data, 0)? != CHUNK || word(data, 16)? != CHUNK
            || word(data, 4)? as usize != data.len() - 8
            || word(data, 20)? as usize != data.len() - 28
            || word(data, 8)? != 1 || word(data, 12)? != 0
            || word(data, 24)? != 1 || word(data, 28)? != 0
            || data[32..48] != [0; 16] {
            return Err(Error::Invalid("Matrix style archive header"));
        }
        let end = data.len() - 8;
        if crc32fast::hash(&data[24..end]) != word(data, end)?
            || crc32fast::hash(&data[8..16]) != word(data, end + 4)? {
            return Err(Error::Invalid("Matrix style checksum"));
        }
        let count = word(data, 48)? as usize;
        if count as u64 > limits.max_objects || count > (end - HEADER_LEN) / 10
            || count as u64 > limits.max_bytes / std::mem::size_of::<StyleEntry>() as u64 {
            return Err(Error::Budget("Matrix style entries"));
        }
        let mut entries = Vec::new();
        entries.try_reserve_exact(count).map_err(|_| Error::Budget("Matrix style entries"))?;
        let mut cursor = HEADER_LEN;
        for _ in 0..count {
            let next = string_end(data, cursor, end)?;
            if next <= cursor + 4 { return Err(Error::Invalid("empty Matrix style key")); }
            if next - cursor - 6 > limits.max_name_bytes.saturating_mul(2) {
                return Err(Error::Budget("Matrix style key"));
            }
            let utf16 = data[cursor + 4..next - 2].chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect::<Vec<_>>();
            let name = String::from_utf16(&utf16).map_err(|_| Error::Invalid("Matrix style key"))?;
            if name.len() > limits.max_name_bytes { return Err(Error::Budget("Matrix style key")); }
            if name.is_empty() || name.contains('\0') { return Err(Error::Invalid("Matrix style key")); }
            let value_type = word(data, next)?;
            let start = checked_end(next, 4, end)?;
            let next = value_end(data, start, value_type, end)?;
            entries.push(StyleEntry { name, value_type, value: data[start..next].to_vec() });
            cursor = next;
        }
        if cursor != end { return Err(Error::Invalid("Matrix style trailing data")); }
        Ok(Self { entries })
    }

    /// Write the verified archive structure, preserving all entry payloads.
    pub fn write(&self, limits: &Limits) -> Result<Vec<u8>> {
        if limits.max_bytes < (HEADER_LEN + 8) as u64 || self.entries.len() as u64 > limits.max_objects {
            return Err(Error::Budget("Matrix style entries"));
        }
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&CHUNK.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&CHUNK.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 16]);
        let count = u32::try_from(self.entries.len()).map_err(|_| Error::Overflow("style entries"))?;
        bytes.extend_from_slice(&count.to_le_bytes());
        for entry in &self.entries {
            if entry.name.is_empty() || entry.name.contains('\0') || entry.name.len() > limits.max_name_bytes {
                return Err(Error::Invalid("Matrix style key"));
            }
            if value_end(&entry.value, 0, entry.value_type, entry.value.len())? != entry.value.len() {
                return Err(Error::Invalid("Matrix style value"));
            }
            let name = entry.name.encode_utf16().collect::<Vec<_>>();
            let count = u32::try_from(name.len() + 1).map_err(|_| Error::Overflow("style key"))?;
            let added = 4_usize.checked_add((count as usize).checked_mul(2).ok_or(Error::Overflow("style key"))?)
                .and_then(|n| n.checked_add(4)).and_then(|n| n.checked_add(entry.value.len()))
                .ok_or(Error::Overflow("style archive"))?;
            if bytes.len().checked_add(added).and_then(|n| n.checked_add(8))
                .is_none_or(|n| n as u64 > limits.max_bytes || n > u32::MAX as usize) {
                return Err(Error::Budget("Matrix style archive"));
            }
            bytes.extend_from_slice(&count.to_le_bytes());
            for ch in name { bytes.extend_from_slice(&ch.to_le_bytes()); }
            bytes.extend_from_slice(&0_u16.to_le_bytes());
            bytes.extend_from_slice(&entry.value_type.to_le_bytes());
            bytes.extend_from_slice(&entry.value);
        }
        let inner_crc = crc32fast::hash(&bytes[24..]);
        bytes.extend_from_slice(&inner_crc.to_le_bytes());
        let outer_crc = crc32fast::hash(&bytes[8..16]);
        bytes.extend_from_slice(&outer_crc.to_le_bytes());
        let outer_length = u32::try_from(bytes.len() - 8).map_err(|_| Error::Overflow("style archive"))?;
        let inner_length = u32::try_from(bytes.len() - 28).map_err(|_| Error::Overflow("style archive"))?;
        bytes[4..8].copy_from_slice(&outer_length.to_le_bytes());
        bytes[20..24].copy_from_slice(&inner_length.to_le_bytes());
        Ok(bytes)
    }
}
