// SPDX-License-Identifier: LGPL-2.1-or-later
//! Read-only canonical measurements. Rust validates/budgets immutable operands;
//! OCCT owns only the synchronous geometric solver, never the document.
use lamynus_core::brep::BrepSourceAccess;
use crate::KernelError;
use lamynus_core::{
    brep::Brep,
    budget::Limits,
    geometry::{Curve, Geometry, Point3, Transform},
};
use std::ffi::{CStr, c_char, c_int};

#[repr(C)]
struct Part {
    kind: c_int,
    degree: c_int,
    periodic: c_int,
    source: *const u8,
    source_len: usize,
    points: *const Point3,
    point_count: usize,
    weights: *const f64,
    knots: *const f64,
    knot_count: usize,
    domain: [f64; 2],
    radius: f64,
    matrix: [[f64; 4]; 4],
    size: [c_int;2],
    degree_v:c_int,
    knots_v:*const f64,
    knot_count_v:usize,
    domain_v:[f64;2],
}
unsafe extern "C" {
    fn lamynus_occt_surface_to_face(
        source: *const Part, periodic_axes: c_int, deflection: f64, angular_deflection: f64, max_points: usize, max_nodes: usize, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_surface_to_face_source(
        source: *const Part, periodic_axes: c_int, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, usize) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_trimmed_surface_face_source(
        source: *const Part, periodic_axes: c_int, uv: *const [f64;2], point_count: usize,
        offsets: *const usize, loop_count: usize, seam_axis: c_int, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, usize) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_curve_source_bounds(parts: *const Part, count: usize, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int) -> c_int;
    fn lamynus_occt_measure_distance(
        a: *const Part,
        ac: usize,
        b: *const Part,
        bc: usize,
        value: *mut f64,
        witnesses: *mut Point3,
        message: *mut c_char,
        capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_point_face_witness(target: *const Part, face_index: c_int,
        point: *const f64, tolerance: f64, max_nodes: usize, output: *mut f64,
        message: *mut c_char, capacity: c_int) -> c_int;
    fn lamynus_occt_measure_edge_length(
        source: *const u8,
        length: usize,
        index: c_int,
        matrix: *const f64,
        points: *const Point3,
        point_count: usize,
        segments: *const [u32; 3],
        segment_count: usize,
        display_edge: u32,
        pick_tolerance: f64,
        segment_tolerance: f64,
        max_points: usize,
        max_nodes: usize,
        value: *mut f64,
        message: *mut c_char,
        capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_split_surface_parts(
        target: *const Part,
        tools: *const Part,
        tool_count: usize,
        pieces: *mut c_int,
        deflection: f64,
        max_points: usize,
        max_nodes: usize,
        max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void,
        message: *mut c_char,
        capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_split_face_isocurve(
        target: *const Part, point: *const f64, direction: c_int, tolerance: f64,
        pieces: *mut c_int, deflection: f64, max_points: usize, max_nodes: usize, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_surface_ray_hit(
        target: *const Part, origin: *const f64, direction: *const f64, reference: *const f64,
        tolerance: f64, output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_surface_ray_hits_uv(
        target: *const Part, origin: *const f64, direction: *const f64, tolerance: f64,
        output: *mut f64, capacity: usize, count: *mut usize, message: *mut c_char, message_capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_ray_hit(
        target: *const Part, face_index: c_int, origin: *const f64, direction: *const f64,
        reference: *const f64, tolerance: f64, triangle: *const f64, deflection: f64, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_ray_frame(
        target: *const Part, face_index: c_int, origin: *const f64, direction: *const f64,
        tolerance: f64, triangle: *const f64, deflection: f64, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_point_frame(
        target: *const Part, face_index: c_int, point: *const f64, tolerance: f64,
        triangle: *const f64, deflection: f64, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_uv_frame(
        target: *const Part, face_index: c_int, uv: *const f64, tolerance: f64, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_uv_grid(
        target: *const Part, face_index: c_int, grid: usize, single_uv: *const f64, max_nodes: usize,
        output: *mut f64, count: *mut usize, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_uv_derivatives(
        target: *const Part, face_index: c_int, uvs: *const f64, count: usize, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_uv_triangles(
        target: *const Part, face_index: c_int, triangles: *const f64, count: usize,
        max_nodes: usize, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_brep_face_ray_hits(
        target: *const Part, face_indices: *const c_int, count: usize,
        origin: *const f64, direction: *const f64, tolerance: f64, triangles: *const f64,
        deflections: *const f64, max_nodes: usize,
        output: *mut f64, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_shrink_face(
        source: *const u8, length: usize, deflection: f64, max_points: usize, max_nodes: usize, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_face_underlying_bounds(source: *const u8, length: usize, bounds: *mut f64,
        message: *mut c_char, capacity: c_int) -> c_int;
    fn lamynus_occt_face_shrink_supported(source: *const u8, length: usize, supported: *mut c_int,
        message: *mut c_char, capacity: c_int) -> c_int;
    fn lamynus_occt_face_periodicity(source: *const u8, length: usize, axes: *mut c_int,
        message: *mut c_char, capacity: c_int) -> c_int;
    fn lamynus_occt_split_boundary_components(
        target: *const Part, tools: *const Part, tool_count: usize, pieces: *mut c_int,
        deflection: f64, max_points: usize, max_nodes: usize, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
    fn lamynus_occt_split_boundary_component(
        source: *const u8, length: usize, index: c_int, deflection: f64,
        max_points: usize, max_nodes: usize, max_bytes: usize,
        sink: unsafe extern "C" fn(*mut std::ffi::c_void, *const crate::brep::Snapshot) -> c_int,
        context: *mut std::ffi::c_void, message: *mut c_char, capacity: c_int,
    ) -> c_int;
}

/// Convert a validated bounded NURBS surface into one owned OCCT face snapshot.
pub fn surface_to_face(
    surface: &lamynus_core::geometry::NurbsSurface, placement: Transform,
    deflection_mm: f64, limits: &Limits,
) -> Result<Brep, KernelError> {
    surface_to_face_with_angle(surface, placement, deflection_mm, 0.3, limits)
}

/// Convert a NURBS surface with an explicit mesher angle in radians.
pub fn surface_to_face_with_angle(
    surface: &lamynus_core::geometry::NurbsSurface, placement: Transform,
    deflection_mm: f64, angular_deflection: f64, limits: &Limits,
) -> Result<Brep, KernelError> {
    if !deflection_mm.is_finite() || deflection_mm <= 0. {
        return Err(KernelError::InvalidInput("invalid surface deflection".into()));
    }
    if !angular_deflection.is_finite() || angular_deflection <= 0.0 || angular_deflection > std::f64::consts::PI {
        return Err(KernelError::InvalidInput("invalid surface angular deflection".into()));
    }
    admit(surface.validate(limits))?;
    admit(placement.validate())?;
    if surface.periodic.iter().any(|p|*p) {admit(surface.certify_repeated_periodic_basis(limits))?;}
    let mut part=surface_part(surface,placement)?;
    // Repeated control rows encode the same active surface as an unclamped
    // nonperiodic B-spline; OCCT's periodic constructor expects a different layout.
    part.periodic=0;
    let budget=crate::brep::snapshot_budget(limits);
    crate::brep::snapshot_via(deflection_mm,limits,|sink,context,message,capacity| {
        // SAFETY: validated borrowed surface arrays and part live for the synchronous call.
        unsafe {lamynus_occt_surface_to_face(&part,i32::from(surface.periodic[0]) | (i32::from(surface.periodic[1]) << 1),deflection_mm,angular_deflection,budget.points,budget.nodes,budget.bytes,sink,context,message,capacity)}
    })
}

/// Convert one validated NURBS face to OCCT source without creating a display mesh.
pub fn surface_to_face_source(surface: &lamynus_core::geometry::NurbsSurface, placement: Transform, limits: &Limits) -> Result<String, KernelError> {
    surface_to_face_source_admitted(surface, placement, limits, |_, _| Ok(()))
}
/// Admit the returned Rust source copy; OCCT conversion transients remain
/// separate from the copy callback and are not bounded by this hook.
pub fn surface_to_face_source_admitted(surface: &lamynus_core::geometry::NurbsSurface, placement: Transform, limits: &Limits,
    mut admit_memory: impl FnMut(u64, u64) -> lamynus_core::Result<()>) -> Result<String, KernelError> {
    admit(surface.validate(limits))?;
    admit(placement.validate())?;
    if surface.periodic.iter().any(|p| *p) { admit(surface.certify_repeated_periodic_basis(limits))?; }
    let mut part = surface_part(surface, placement)?;
    part.periodic = 0;
    let mut context = crate::brep::AdmittedBytesContext::new(crate::brep::byte_bound(limits), &mut admit_memory);
    let mut message = [0i8; 512];
    // SAFETY: the surface arrays, callback context and output buffer outlive the synchronous call.
    let status = unsafe { lamynus_occt_surface_to_face_source(&part,
        i32::from(surface.periodic[0]) | (i32::from(surface.periodic[1]) << 1),
        crate::brep::byte_bound(limits), crate::brep::receive_admitted_bytes,
        (&mut context as *mut crate::brep::AdmittedBytesContext<'_>).cast(), message.as_mut_ptr(), 512) };
    if let Some(error) = context.error { return Err(KernelError::InvalidInput(error.to_string())); }
    if status != 0 { return Err(error(status, &message)); }
    if context.bytes.is_empty() { return Err(KernelError::InvalidInput("surface face source missing".into())); }
    String::from_utf8(context.bytes).map_err(|_| KernelError::InvalidInput("surface face source encoding".into()))
}

/// Bounds evaluated by OCCT from the curve source after its world placement.
/// Periodic/seamed NURBS are refused until their source parameterization is certified.
pub fn curve_source_bounds_supported(curve: &Curve) -> bool {
    match curve {
        Curve::Nurbs(n) => !n.periodic && n.seam.is_none(),
        Curve::Polycurve { segments, .. } => segments.iter().all(curve_source_bounds_supported),
        _ => true,
    }
}

pub fn curve_source_bounds(curve: &Curve, transform: Transform, limits: &Limits) -> Result<[f64; 6], KernelError> {
    admit(curve.validate(limits))?;
    admit(transform.validate())?;
    if !curve_source_bounds_supported(curve) { return Err(KernelError::InvalidInput("periodic or seamed curve bounds unsupported".into())); }
    let mut parts = Vec::new(); let mut owned = Vec::new();
    curve_parts(curve, transform, &mut parts, &mut owned, limits)?;
    if parts.is_empty() || parts.len() as u64 > limits.max_nodes || parts.len() as u64 > limits.max_outputs {
        return Err(KernelError::InvalidInput("curve bounds part budget".into()));
    }
    let bytes = parts.len().checked_mul(std::mem::size_of::<Part>()).ok_or_else(|| KernelError::InvalidInput("curve bounds allocation".into()))?;
    if bytes as u64 > limits.max_bytes { return Err(KernelError::InvalidInput("curve bounds memory budget".into())); }
    let mut output = [0.; 6]; let mut message = [0 as c_char; 512];
    // SAFETY: parts borrow the live curve and owned buffers for this synchronous call.
    let status = unsafe { lamynus_occt_curve_source_bounds(parts.as_ptr(), parts.len(),
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status != 0 { return Err(error(status, &message)); }
    if output.iter().any(|value| !value.is_finite()) || (0..3).any(|axis| output[axis] > output[axis+3]) {
        return Err(KernelError::Failure("invalid curve bounds output".into()));
    }
    Ok(output)
}

/// Construct a temporary OCCT face from validated UV polygon trims. Native
/// transient allocations remain outside the Rust callback's accounting.
pub fn trimmed_surface_to_face_source_admitted(trim: &lamynus_core::rhino_semantics::TrimmedSurface, limits: &Limits,
    mut admit_memory: impl FnMut(u64,u64)->lamynus_core::Result<()>) -> Result<String,KernelError> {
    use lamynus_core::budget::Usage;
    admit(trim.validate(limits))?;
    admit(lamynus_core::rhino_semantics::validate_trim_loop_topology_for_display(trim))?;
    let surface=&trim.underlying;
    if trim.reversed {return Err(KernelError::InvalidInput("reversed trim export unsupported".into()));}
    if surface.periodic.iter().any(|p|*p) {admit(surface.certify_repeated_periodic_basis(limits))?;}
    let mut seam_axis=None;
    let mut closed_axis_touched=false;
    for axis in 0..2 {
        let degree=surface.degree[axis];let count=surface.size[axis];let knots=&surface.knots[axis];
        let closed=surface.periodic[axis] || (surface.domain[axis]==[knots[degree],knots[count]]
            && knots[..=degree].iter().all(|k|*k==knots[degree]) && knots[count..].iter().all(|k|*k==knots[count])
            && (0..surface.size[1-axis]).all(|j| {
                let (a,b)=if axis==0 {(j,(count-1)*surface.size[1]+j)} else {(j*surface.size[1],j*surface.size[1]+count-1)};
                surface.poles[a]==surface.poles[b] && surface.weights[a]==surface.weights[b]
            }));
        if closed && std::iter::once(&trim.outer).chain(&trim.inners).flatten().any(|p|p[axis]==surface.domain[axis][0] || p[axis]==surface.domain[axis][1]) {
            let ends=surface.domain[axis];let other=1-axis;
            let start=trim.outer.iter().map(|p|p[axis]).fold(f64::INFINITY,f64::min);
            let end=trim.outer.iter().map(|p|p[axis]).fold(f64::NEG_INFINITY,f64::max);
            let low=trim.outer.iter().map(|p|p[other]).fold(f64::INFINITY,f64::min);
            let high=trim.outer.iter().map(|p|p[other]).fold(f64::NEG_INFINITY,f64::max);
            let rectangle=trim.outer.len()==4 && start<end && low<high && trim.outer.iter().enumerate().all(|(i,p)| {
                let q=trim.outer[(i+1)%4];(p[axis]==start||p[axis]==end) && (p[other]==low||p[other]==high)
                    && ((p[axis]==q[axis])!=(p[other]==q[other]))
            });
            let scale=ends.into_iter().chain([low,high]).map(f64::abs).fold(1_f64,f64::max);
            let guard=128.*f64::EPSILON*scale;
            let holes_clear=guard.is_finite() && trim.inners.iter().flatten().all(|p|p[axis]>ends[0]+guard&&p[axis]<ends[1]-guard);
            let full_domain=surface.domain[axis]==[knots[degree],knots[count]];
            let touches_start=start==ends[0];let touches_end=end==ends[1];
            if !rectangle || !holes_clear || !full_domain || closed_axis_touched || !(touches_start||touches_end) {
                return Err(KernelError::InvalidInput("trimmed face seam unsupported".into()));
            }
            closed_axis_touched=true;
            if touches_start && touches_end {seam_axis=Some(axis);}
        }
    }
    let count=std::iter::once(&trim.outer).chain(&trim.inners).try_fold(0usize,|n,p|n.checked_add(p.len()))
        .ok_or_else(||KernelError::InvalidInput("trim edge overflow".into()))?;
    if count>lamynus_core::rhino_semantics::TRIM_DISPLAY_MAX_EDGES {return Err(KernelError::InvalidInput("trimmed face exceeds edge limit".into()));}
    let loops=trim.inners.len().checked_add(1).ok_or_else(||KernelError::InvalidInput("trim loop overflow".into()))?;
    let mut scratch=Usage::array::<[f64;2]>(count).and_then(|a|Ok(a.bytes.checked_add(Usage::array::<usize>(loops+1)?.bytes)
        .ok_or(lamynus_core::Error::Overflow("trim face scratch"))?)).map_err(|e|KernelError::InvalidInput(e.to_string()))?;
    admit(admit_memory(0,scratch))?;
    let mut points=Vec::new();points.try_reserve_exact(count).map_err(|_|KernelError::Failure("trim face allocation".into()))?;
    let mut offsets=Vec::new();offsets.try_reserve_exact(loops+1).map_err(|_|KernelError::Failure("trim face allocation".into()))?;
    let actual=Usage::array::<[f64;2]>(points.capacity()).and_then(|a|Ok(a.bytes.checked_add(Usage::array::<usize>(offsets.capacity())?.bytes)
        .ok_or(lamynus_core::Error::Overflow("trim face scratch"))?)).map_err(|e|KernelError::InvalidInput(e.to_string()))?;
    if actual>scratch {admit(admit_memory(0,actual))?;scratch=actual;}
    offsets.push(0);
    for (index,polygon) in std::iter::once(&trim.outer).chain(&trim.inners).enumerate() {
        let origin=polygon[0];let mut area=0.;let mut magnitude=0.;
        for i in 0..polygon.len() {
            let a=polygon[i];let b=polygon[(i+1)%polygon.len()];
            let x=(a[0]-origin[0])*(b[1]-origin[1]);let y=(a[1]-origin[1])*(b[0]-origin[0]);
            area+=x-y;magnitude+=x.abs()+y.abs();
        }
        if !area.is_finite() || !magnitude.is_finite() || area.abs()<=128.*f64::EPSILON*magnitude {
            return Err(KernelError::InvalidInput("trim loop orientation uncertain".into()));
        }
        if (area>0.)==(index==0) {points.extend(polygon.iter().copied());}
        else {points.extend(polygon.iter().rev().copied());}
        offsets.push(points.len());
    }
    // For the newly supported large trims, reserve an estimated native
    // working allowance before entering OCCT. This is a headroom heuristic,
    // not a measured upper bound on native or process allocations.
    let native_headroom=if count>128 {
        u64::try_from(count).map_err(|_|KernelError::InvalidInput("trim face headroom overflow".into()))?
            .checked_mul(64*1024).and_then(|n|n.checked_add(4*1024*1024))
            .ok_or_else(||KernelError::InvalidInput("trim face headroom overflow".into()))?
    } else {0};
    if native_headroom>0 {admit(admit_memory(scratch,native_headroom))?;}
    let guarded_scratch=scratch.checked_add(native_headroom)
        .ok_or_else(||KernelError::InvalidInput("trim face headroom overflow".into()))?;
    let mut part=surface_part(surface,Transform::identity())?;part.periodic=0;
    let mut admission=|live:u64,pending:u64|admit_memory(live.checked_add(guarded_scratch).ok_or(lamynus_core::Error::Overflow("trim face scratch"))?,pending);
    let mut context=crate::brep::AdmittedBytesContext::new(crate::brep::byte_bound(limits),&mut admission);
    let mut message=[0i8;512];
    // SAFETY: all input arrays and the callback context remain live for this synchronous call.
    let status=unsafe {lamynus_occt_trimmed_surface_face_source(&part,
        i32::from(surface.periodic[0]) | (i32::from(surface.periodic[1])<<1),points.as_ptr(),points.len(),offsets.as_ptr(),loops,seam_axis.map_or(-1,|axis|axis as c_int),
        crate::brep::byte_bound(limits),crate::brep::receive_admitted_bytes,(&mut context as *mut crate::brep::AdmittedBytesContext<'_>).cast(),message.as_mut_ptr(),512)};
    if let Some(error)=context.error {return Err(KernelError::InvalidInput(error.to_string()));}
    if status!=0 {return Err(error(status,&message));}
    if context.bytes.is_empty() {return Err(KernelError::InvalidInput("trimmed face source missing".into()));}
    String::from_utf8(context.bytes).map_err(|_|KernelError::InvalidInput("trimmed face source encoding".into()))
}
fn error(status: c_int, message: &[c_char]) -> KernelError {
    // SAFETY: the adapter NUL-terminates the fixed buffer on every error.
    let text = unsafe { CStr::from_ptr(message.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    if status == 1 {
        KernelError::InvalidInput(text)
    } else {
        KernelError::Failure(text)
    }
}
fn admit(result: lamynus_core::Result<impl Sized>) -> Result<(), KernelError> {
    result
        .map(|_| ())
        .map_err(|e| KernelError::InvalidInput(e.to_string()))
}
impl Part {
    fn new(transform: Transform) -> Self {
        Self {
            kind: 0,
            degree: 0,
            periodic: 0,
            source: std::ptr::null(),
            source_len: 0,
            points: std::ptr::null(),
            point_count: 0,
            weights: std::ptr::null(),
            knots: std::ptr::null(),
            knot_count: 0,
            domain: [0., 1.],
            radius: 0.,
            matrix: transform.0,
            size:[0;2],degree_v:0,knots_v:std::ptr::null(),knot_count_v:0,domain_v:[0.,1.],
        }
    }
}
fn curve_parts(
    curve: &Curve,
    transform: Transform,
    parts: &mut Vec<Part>,
    owned: &mut Vec<Vec<Point3>>,
    limits: &Limits,
) -> Result<(), KernelError> {
    if let Curve::Polycurve { segments, .. } = curve {
        for c in segments {
            curve_parts(c, transform, parts, owned, limits)?;
        }
        return Ok(());
    }
    let mut p = Part::new(transform);
    match curve {
        Curve::Line { start, end, .. } => {
            p.kind = 2;
            owned.push(vec![*start, *end]);
            p.points = owned.last().unwrap().as_ptr();
            p.point_count = 2;
        }
        Curve::Circle {
            center,
            x,
            y,
            radius,
            domain,
            angle_domain,
        } => {
            p.kind = 3;
            owned.push(vec![*center, *x, *y]);
            p.points = owned.last().unwrap().as_ptr();
            p.point_count = 3;
            p.radius = *radius;
            p.domain = angle_domain.unwrap_or(*domain);
        }
        Curve::Nurbs(n) => {
            if n.periodic { admit(n.certify_repeated_periodic_basis(limits))?; }
            p.kind = 4;
            p.points = n.poles.as_ptr();
            p.point_count = n.poles.len();
            p.weights = n.weights.as_ptr();
            p.knots = n.knots.as_ptr();
            p.knot_count = n.knots.len();
            p.degree = n.degree as c_int;
            // Certified repeated bases have an equivalent extended nonperiodic
            // representation; OCCT's periodic constructor uses another layout.
            p.periodic = 0;
            p.domain = n.domain;
        }
        Curve::Polycurve { .. } => unreachable!(),
    }
    parts.push(p);
    Ok(())
}
fn surface_part(s: &lamynus_core::geometry::NurbsSurface, transform: Transform) -> Result<Part,KernelError> {
    let mut p=Part::new(transform);
    p.kind=6;p.points=s.poles.as_ptr();p.point_count=s.poles.len();p.weights=s.weights.as_ptr();
    p.degree=c_int::try_from(s.degree[0]).map_err(|_|KernelError::InvalidInput("surface U degree".into()))?;
    p.degree_v=c_int::try_from(s.degree[1]).map_err(|_|KernelError::InvalidInput("surface V degree".into()))?;
    p.periodic=i32::from(s.periodic[0])|(i32::from(s.periodic[1])<<1);
    p.size=[c_int::try_from(s.size[0]).map_err(|_|KernelError::InvalidInput("surface U size".into()))?,c_int::try_from(s.size[1]).map_err(|_|KernelError::InvalidInput("surface V size".into()))?];
    p.knots=s.knots[0].as_ptr();p.knot_count=s.knots[0].len();p.knots_v=s.knots[1].as_ptr();p.knot_count_v=s.knots[1].len();p.domain=s.domain[0];p.domain_v=s.domain[1];
    Ok(p)
}

fn parts(
    geometry: &Geometry,
    transform: Transform,
    limits: &Limits,
    owned: &mut Vec<Vec<Point3>>,
) -> Result<Vec<Part>, KernelError> {
    admit(geometry.validate(limits))?;
    admit(transform.validate())?;
    let mut out = Vec::new();
    let mut p = Part::new(transform);
    match geometry {
        Geometry::Brep(b) => {
            p.source = b.source().as_ptr();
            p.source_len = b.source().len();
            out.push(p);
        }
        Geometry::Point(point) => {
            p.kind = 1;
            p.points = point;
            p.point_count = 1;
            out.push(p);
        }
        Geometry::Curve(c) => curve_parts(c, transform, &mut out, owned, limits)?,
        Geometry::Surface(s)=>out.push(surface_part(s,transform)?),
        Geometry::Mesh(mesh) => {
            for face in &mesh.faces {
                if face.len()!=3{return Err(KernelError::InvalidInput("distance on polygon mesh needs an explicit triangulation".into()));}
                for i in 1..face.len() - 1 {
                    let mut p = Part::new(transform);
                    p.kind = 5;
                    owned.push(vec![
                        mesh.vertices[face[0] as usize],
                        mesh.vertices[face[i] as usize],
                        mesh.vertices[face[i + 1] as usize],
                    ]);
                    p.points = owned.last().unwrap().as_ptr();
                    p.point_count = 3;
                    out.push(p);
                }
            }
        }
        _ => {
            return Err(KernelError::InvalidInput(
                "object distance expects point, curve, mesh or canonical BRep".into(),
            ));
        }
    }
    if out.is_empty() || out.len() as u64 > limits.max_nodes {
        return Err(KernelError::InvalidInput(
            "object distance operand budget".into(),
        ));
    }
    Ok(out)
}
#[derive(Debug, Clone, Copy)]
pub struct Distance {
    pub millimetres: f64,
    pub points: [Point3; 2],
}

/// Split an exact surface or the boundary faces of a BRep with independently placed tools.
/// The result is an owned open BRep partition in world coordinates; no document state is changed.
pub fn split_surface_by_geometry(
    target: &Geometry,
    placement: Transform,
    cutters: &[(&Geometry, Transform)],
    deflection_mm: f64,
    limits: &Limits,
) -> Result<crate::editing::SplitResult, KernelError> {
    if !matches!(target, Geometry::Surface(_) | Geometry::Brep(_))
        || cutters.is_empty()
        || !deflection_mm.is_finite()
        || deflection_mm <= 0.0
    {
        return Err(KernelError::InvalidInput("invalid surface split inputs".into()));
    }
    if matches!(target, Geometry::Surface(surface) if surface.reversed) {
        return Err(KernelError::InvalidInput("reversed surface splitting is not supported".into()));
    }
    let mut owned = Vec::new();
    let target_parts = parts(target, placement, limits, &mut owned)?;
    let mut tools = Vec::new();
    for (geometry, transform) in cutters {
        if !matches!(geometry, Geometry::Curve(_) | Geometry::Surface(_) | Geometry::Brep(_)) {
            return Err(KernelError::InvalidInput("invalid surface splitting tool".into()));
        }
        tools.extend(parts(geometry, *transform, limits, &mut owned)?);
        if tools.len() as u64 > limits.max_nodes {
            return Err(KernelError::InvalidInput("surface splitting tool budget".into()));
        }
    }
    let budget = crate::brep::snapshot_budget(limits);
    let mut pieces = 0;
    let brep = crate::brep::snapshot_via(deflection_mm, limits, |sink, context, message, capacity| {
        // SAFETY: geometry, owned point arrays and part buffers live until the synchronous call ends.
        unsafe {
            lamynus_occt_split_surface_parts(target_parts.as_ptr(), tools.as_ptr(), tools.len(),
                &mut pieces, deflection_mm, budget.points, budget.nodes, budget.bytes,
                sink, context, message, capacity)
        }
    })?;
    let pieces = usize::try_from(pieces).map_err(|_| KernelError::Failure("invalid split count".into()))?;
    let measured = crate::creation::measure(&brep, limits)
        .map_err(|e| KernelError::Failure(format!("split surface measurement: {e}")))?;
    if measured.faces != pieces {
        return Err(KernelError::Failure("split surface face count mismatch".into()));
    }
    Ok(crate::editing::SplitResult { brep, pieces })
}

/// Split one open BRep face at the U, V or both isocurves through a world point.
pub fn split_face_isocurve(
    target: &Geometry, placement: Transform, point: Point3, direction: i32,
    tolerance: Option<f64>, deflection_mm: f64, limits: &Limits,
) -> Result<crate::editing::SplitResult, KernelError> {
    if !matches!(target, Geometry::Brep(_)) || !(0..=2).contains(&direction)
        || !deflection_mm.is_finite() || deflection_mm <= 0.
        || tolerance.is_some_and(|t| !t.is_finite() || t < 0.) {
        return Err(KernelError::InvalidInput("invalid face isocurve inputs".into()));
    }
    let mut owned = Vec::new();
    let target_parts = parts(target, placement, limits, &mut owned)?;
    let budget = crate::brep::snapshot_budget(limits);
    let mut pieces = 0;
    let brep = crate::brep::snapshot_via(deflection_mm, limits, |sink, context, message, capacity| {
        // SAFETY: operand and point buffers live until the synchronous native call returns.
        unsafe { lamynus_occt_split_face_isocurve(target_parts.as_ptr(), point.as_ptr(), direction,
            tolerance.unwrap_or(-1.), &mut pieces, deflection_mm, budget.points, budget.nodes, budget.bytes,
            sink, context, message, capacity) }
    })?;
    let pieces = usize::try_from(pieces).map_err(|_| KernelError::Failure("invalid isocurve count".into()))?;
    let measured = crate::creation::measure(&brep, limits)
        .map_err(|e| KernelError::Failure(format!("split isocurve measurement: {e}")))?;
    if pieces < 2 || pieces as u64 > limits.max_outputs || measured.faces != pieces {
        return Err(KernelError::Failure("invalid isocurve output topology or budget".into()));
    }
    Ok(crate::editing::SplitResult { brep, pieces })
}

/// Intersect a forward world-space ray with one exact face, choosing the hit nearest a display reference.
#[derive(Debug, Clone, Copy)]
pub struct SurfaceRayUvHit {
    pub point: Point3,
    pub uv: [f64; 2],
    pub distance: f64,
}

/// Bounded, unordered forward ray intersections. The caller must classify UV
/// against trim and handle coincident or ambiguous hits before accepting one.
pub fn surface_ray_hits_uv(
    target: &Geometry, placement: Transform, origin: Point3, direction: Point3,
    tolerance: f64, limits: &Limits,
) -> Result<Vec<SurfaceRayUvHit>, KernelError> {
    const MAX_HITS: usize = 32;
    if !matches!(target, Geometry::Surface(_))
        || !origin.iter().chain(direction.iter()).all(|v|v.is_finite())
        || !tolerance.is_finite() || tolerance<=0. {
        return Err(KernelError::InvalidInput("invalid surface UV ray input".into()));
    }
    let mut owned=Vec::new();
    let target_parts=parts(target,placement,limits,&mut owned)?;
    if target_parts.len()!=1 {return Err(KernelError::InvalidInput("surface UV ray needs one face".into()));}
    let mut raw=[[0_f64;6];MAX_HITS];let mut count=0usize;let mut message=[0 as c_char;512];
    // SAFETY: the operand and fixed output buffers remain valid for the synchronous call.
    let status=unsafe {lamynus_occt_surface_ray_hits_uv(target_parts.as_ptr(),origin.as_ptr(),direction.as_ptr(),tolerance,
        raw.as_mut_ptr().cast(),MAX_HITS,&mut count,message.as_mut_ptr(),message.len() as c_int)};
    if status!=0 {return Err(error(status,&message));}
    if count>MAX_HITS || count as u64>limits.max_outputs {return Err(KernelError::InvalidInput("surface UV ray hit limit".into()));}
    let mut hits=Vec::new();hits.try_reserve_exact(count).map_err(|_|KernelError::Failure("surface UV ray allocation".into()))?;
    for h in &raw[..count] {
        if !h.iter().all(|v|v.is_finite()) || h[5]<0. {return Err(KernelError::Failure("invalid surface UV ray hit".into()));}
        hits.push(SurfaceRayUvHit {point:[h[0],h[1],h[2]],uv:[h[3],h[4]],distance:h[5]});
    }
    Ok(hits)
}

/// Intersect a forward world-space ray with one exact face, choosing the hit nearest a display reference.
pub fn surface_ray_hit(
    target: &Geometry, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, limits: &Limits,
) -> Result<Point3, KernelError> {
    try_surface_ray_hit(target, placement, origin, direction, reference, tolerance, limits)?
        .ok_or_else(|| KernelError::InvalidInput("viewport ray misses exact surface".into()))
}

/// Return None only for a completed ray query with no intersection. Invalid
/// input, ambiguous hits and native failures remain errors.
pub fn try_surface_ray_hit(
    target: &Geometry, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, limits: &Limits,
) -> Result<Option<Point3>, KernelError> {
    if !matches!(target, Geometry::Surface(_) | Geometry::Brep(_))
        || !origin.iter().chain(direction.iter()).chain(reference.iter()).all(|v| v.is_finite())
        || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("invalid surface ray input".into()));
    }
    let mut owned = Vec::new();
    let target_parts = parts(target, placement, limits, &mut owned)?;
    if target_parts.len() != 1 { return Err(KernelError::InvalidInput("surface ray needs one face".into())); }
    let mut output = [0.; 3];
    let mut message = [0 as c_char; 512];
    // SAFETY: all part buffers and fixed outputs live until the synchronous native call returns.
    let status = unsafe { lamynus_occt_surface_ray_hit(target_parts.as_ptr(), origin.as_ptr(), direction.as_ptr(),
        reference.as_ptr(), tolerance, output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    if !output.iter().all(|v| v.is_finite()) { return Err(KernelError::Failure("invalid surface ray output".into())); }
    Ok(Some(output))
}

/// Intersect a specific canonical B-rep face in world space at its first forward hit.
/// The UUID is resolved only within this validated source snapshot; callers must
/// separately verify their scene epoch, instance path, camera and source stamp.
/// `reference` is retained for adapter compatibility and validated, but does not
/// choose which intersection is visible.
pub fn brep_face_ray_hit(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, limits: &Limits,
) -> Result<Point3, KernelError> {
    try_brep_face_ray_hit(brep, face, placement, origin, direction, reference, tolerance, limits)?
        .ok_or_else(|| KernelError::InvalidInput("viewport ray misses exact BRep face".into()))
}

/// A geometric miss is distinct from invalid input or a native failure.
pub fn try_brep_face_ray_hit(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, limits: &Limits,
) -> Result<Option<Point3>, KernelError> {
    try_brep_face_ray_hit_inner(brep, face, placement, origin, direction, reference, tolerance, None, limits)
}

pub type FaceWitness = ([Point3; 3], f64);

/// Frame on a validated source face. Point and directions are world-space;
/// UV is evaluated on the unplaced source face in this source snapshot.
#[derive(Debug, Clone, Copy)]
pub struct BrepFaceRayFrame {
    pub point: Point3,
    pub uv: [f64; 2],
    pub u_tangent: Point3,
    pub normal: Point3,
}

/// Exact first derivatives at a classified UV on a selected source face.
#[derive(Debug, Clone, Copy)]
pub struct BrepFaceUvDerivatives {
    pub point: Point3,
    pub du: Point3,
    pub dv: Point3,
    pub normal: Point3,
}

/// Check UV triangles against the exact selected face boundary, including holes.
/// Contact with a true trim boundary returns false. Full periodic charts may cross a seam; degenerate edges require valid pcurves.
pub fn brep_face_uv_triangles_inside(brep: &dyn BrepSourceAccess, face: uuid::Uuid,
    triangles: &[[[f64; 2]; 3]], limits: &Limits) -> Result<bool, KernelError> {
    admit(brep.validate(limits))?;
    if triangles.is_empty() || triangles.len() as u64 > limits.max_nodes
        || triangles.len() as u64 > limits.max_outputs || triangles.iter().flatten().flatten().any(|v| !v.is_finite()) {
        return Err(KernelError::InvalidInput("invalid BRep UV triangle batch".into()));
    }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut message = [0 as c_char; 512];
    // SAFETY: the contiguous UV input and immutable source remain valid for the call.
    let status = unsafe { lamynus_occt_brep_face_uv_triangles(&part, face_index, triangles.as_ptr().cast(), triangles.len(),
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), message.as_mut_ptr(), message.len() as c_int) };
    match status { 0 => Ok(true), 3 => Ok(false), _ => Err(error(status, &message)) }
}

/// Evaluate a bounded batch using one reconstruction of the named B-rep.
/// A UV outside the trimmed face returns `None` for the whole batch.
pub fn try_brep_face_uv_derivatives(brep: &dyn BrepSourceAccess, face: uuid::Uuid,
    placement: Transform, uvs: &[[f64; 2]], limits: &Limits) -> Result<Option<Vec<BrepFaceUvDerivatives>>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    if uvs.is_empty() || uvs.len() as u64 > limits.max_nodes || uvs.len() as u64 > limits.max_outputs
        || uvs.iter().flatten().any(|value| !value.is_finite()) {
        return Err(KernelError::InvalidInput("invalid BRep UV derivative batch".into()));
    }
    let bytes = uvs.len().checked_mul(std::mem::size_of::<[f64; 12]>() + std::mem::size_of::<BrepFaceUvDerivatives>())
        .ok_or_else(|| KernelError::InvalidInput("BRep UV derivative batch overflow".into()))?;
    if bytes as u64 > limits.max_bytes { return Err(KernelError::InvalidInput("BRep UV derivative batch budget".into())); }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let inverse = lamynus_core::top11::inverse_affine(placement).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut raw = Vec::<[f64; 12]>::new();
    raw.try_reserve_exact(uvs.len()).map_err(|_| KernelError::Failure("BRep UV derivative allocation".into()))?;
    raw.resize(uvs.len(), [0.; 12]);
    let mut message = [0 as c_char; 512];
    // SAFETY: validated immutable inputs and allocated fixed-width output remain live during the call.
    let status = unsafe { lamynus_occt_brep_face_uv_derivatives(&part, face_index, uvs.as_ptr().cast(), uvs.len(),
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), raw.as_mut_ptr().cast(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    let mut result = Vec::new();
    result.try_reserve_exact(uvs.len()).map_err(|_| KernelError::Failure("BRep UV derivative allocation".into()))?;
    for values in raw {
        if values.iter().any(|value| !value.is_finite()) { return Err(KernelError::Failure("invalid BRep UV derivative output".into())); }
        let vector = |v: Point3| std::array::from_fn(|i| (0..3).map(|j| placement.0[i][j] * v[j]).sum());
        let mut normal: Point3 = std::array::from_fn(|i| (0..3).map(|j| inverse.0[j][i] * values[9+j]).sum());
        let length = normal[0].hypot(normal[1]).hypot(normal[2]);
        if !length.is_finite() || length <= 0. { return Err(KernelError::Failure("invalid transformed BRep normal".into())); }
        normal.iter_mut().for_each(|value| *value /= length);
        let point = placement.point([values[0], values[1], values[2]]).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
        let du: Point3 = vector([values[3], values[4], values[5]]);
        let dv: Point3 = vector([values[6], values[7], values[8]]);
        if du.iter().chain(dv.iter()).any(|value| !value.is_finite()) { return Err(KernelError::Failure("invalid transformed BRep derivative".into())); }
        result.push(BrepFaceUvDerivatives { point, du, dv, normal });
    }
    Ok(Some(result))
}

fn world_brep_face_frame(output: [f64; 11], placement: Transform, inverse: Transform) -> Result<BrepFaceRayFrame, KernelError> {
    if !output.iter().all(|v| v.is_finite()) { return Err(KernelError::Failure("invalid BRep face frame output".into())); }
    let point = placement.point([output[0], output[1], output[2]]).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let normalize = |v: Point3| -> Result<Point3, KernelError> {
        let length = v[0].hypot(v[1]).hypot(v[2]);
        if !length.is_finite() || length == 0. { return Err(KernelError::Failure("invalid transformed BRep face frame".into())); }
        Ok(v.map(|x| x / length))
    };
    let tangent = normalize(std::array::from_fn(|i| (0..3).map(|j| placement.0[i][j] * output[5+j]).sum()))?;
    let normal = normalize(std::array::from_fn(|i| (0..3).map(|j| inverse.0[j][i] * output[8+j]).sum()))?;
    Ok(BrepFaceRayFrame { point, uv: [output[3], output[4]], u_tangent: tangent, normal })
}

/// Sample an interior UV grid on the selected trimmed face in one native call.
pub fn brep_face_uv_grid(brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform,
    grid: usize, single_uv: [f64; 2], limits: &Limits) -> Result<Vec<BrepFaceRayFrame>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    let capacity = grid.checked_mul(grid).ok_or_else(|| KernelError::InvalidInput("BRep UV grid overflow".into()))?;
    if !(1..=10).contains(&grid) || capacity as u64 > limits.max_outputs || capacity as u64 > limits.max_nodes
        || (capacity * std::mem::size_of::<[f64; 11]>()) as u64 > limits.max_bytes
        || single_uv.iter().any(|v| !v.is_finite()) {
        return Err(KernelError::InvalidInput("invalid BRep UV grid".into()));
    }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let inverse = lamynus_core::top11::inverse_affine(placement).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr(); part.source_len = brep.source().len();
    let mut raw = [[0.; 11]; 100];
    let mut count = 0;
    let mut message = [0 as c_char; 512];
    // SAFETY: native code receives fixed buffers large enough for grid² <= 100 results.
    let status = unsafe { lamynus_occt_brep_face_uv_grid(&part, face_index, grid, single_uv.as_ptr(),
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), raw.as_mut_ptr().cast(), &mut count,
        message.as_mut_ptr(), message.len() as c_int) };
    if status != 0 { return Err(error(status, &message)); }
    if count > capacity { return Err(KernelError::Failure("invalid BRep UV grid count".into())); }
    raw[..count].iter().map(|value| world_brep_face_frame(*value, placement, inverse)).collect()
}

fn source_face_tolerance(placement: Transform, tolerance: f64) -> Result<f64, KernelError> {
    let row_norm = (0..3).map(|i| (0..3).map(|j| placement.0[i][j].abs()).sum::<f64>()).fold(0., f64::max);
    let col_norm = (0..3).map(|j| (0..3).map(|i| placement.0[i][j].abs()).sum::<f64>()).fold(0., f64::max);
    let local = tolerance / (row_norm.sqrt() * col_norm.sqrt());
    if !local.is_finite() || local <= 0. { return Err(KernelError::InvalidInput("invalid BRep face tolerance under placement".into())); }
    Ok(local)
}

/// Intersect the named trimmed source face with a forward ray. If supplied,
/// the display witness must resolve to that same face; a miss returns `None`.
/// Callers must revalidate the document stamp and viewport pick separately.
pub fn try_brep_face_ray_frame(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform,
    origin: Point3, direction: Point3, tolerance: f64, witness: Option<FaceWitness>, limits: &Limits,
) -> Result<Option<BrepFaceRayFrame>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    if !origin.iter().chain(direction.iter()).all(|v| v.is_finite()) || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("invalid BRep face frame input".into()));
    }
    if let Some((triangle, deflection)) = &witness {
        if !deflection.is_finite() || *deflection <= 0. || !(deflection + tolerance).is_finite()
            || triangle.iter().flatten().any(|v| !v.is_finite()) {
            return Err(KernelError::InvalidInput("invalid BRep face frame witness".into()));
        }
    }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let inverse = lamynus_core::top11::inverse_affine(placement).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let local_origin = inverse.point(origin).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let local_direction: Point3 = std::array::from_fn(|i| (0..3).map(|j| inverse.0[i][j] * direction[j]).sum());
    if !local_direction.iter().all(|value| value.is_finite()) {
        return Err(KernelError::InvalidInput("invalid local BRep face ray".into()));
    }
    // An upper bound on the forward transform's operator norm keeps the
    // source-space tolerance conservative for non-uniform scale and shear.
    let local_tolerance = source_face_tolerance(placement, tolerance)?;
    if witness.as_ref().is_some_and(|(_, deflection)| !(deflection + local_tolerance).is_finite()) {
        return Err(KernelError::InvalidInput("invalid BRep face frame witness tolerance".into()));
    }
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut output = [0.; 11];
    let mut message = [0 as c_char; 512];
    // SAFETY: the immutable source, optional witness and fixed-size output outlive the synchronous call.
    let status = unsafe { lamynus_occt_brep_face_ray_frame(&part, face_index, local_origin.as_ptr(), local_direction.as_ptr(), local_tolerance,
        witness.as_ref().map_or(std::ptr::null(), |(t, _)| t.as_ptr().cast()), witness.as_ref().map_or(0., |(_, d)| *d),
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    Ok(Some(world_brep_face_frame(output, placement, inverse)?))
}

/// Find a unique interior frame on the selected trimmed source face within a
/// conservative world tolerance. Boundary or ambiguous solutions return None.
pub fn try_brep_face_point_frame(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform,
    point: Point3, tolerance: f64, witness: FaceWitness, limits: &Limits,
) -> Result<Option<BrepFaceRayFrame>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    if !point.iter().all(|v| v.is_finite()) || !tolerance.is_finite() || tolerance <= 0.
        || !witness.1.is_finite() || witness.1 <= 0. || witness.0.iter().flatten().any(|v| !v.is_finite()) {
        return Err(KernelError::InvalidInput("invalid BRep point frame input".into()));
    }
    let inverse = lamynus_core::top11::inverse_affine(placement).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let local_point = inverse.point(point).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let local_tolerance = source_face_tolerance(placement, tolerance)?;
    if !(witness.1 + local_tolerance).is_finite() { return Err(KernelError::InvalidInput("invalid BRep point witness tolerance".into())); }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut output = [0.; 11];
    let mut message = [0 as c_char; 512];
    // SAFETY: the validated source, witness and fixed buffers remain live for this synchronous call.
    let status = unsafe { lamynus_occt_brep_face_point_frame(&part, face_index, local_point.as_ptr(), local_tolerance,
        witness.0.as_ptr().cast(), witness.1, usize::try_from(limits.max_nodes).unwrap_or(usize::MAX),
        output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    Ok(Some(world_brep_face_frame(output, placement, inverse)?))
}

/// Resolve saved source UV on the named trimmed B-rep face. A UV in a hole or
/// outside the face returns None. Callers must verify the source revision.
pub fn try_brep_face_uv_frame(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform,
    uv: [f64; 2], tolerance: f64, limits: &Limits,
) -> Result<Option<BrepFaceRayFrame>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    if !uv.iter().all(|value| value.is_finite()) || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("invalid BRep UV frame input".into()));
    }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let inverse = lamynus_core::top11::inverse_affine(placement).map_err(|error| KernelError::InvalidInput(error.to_string()))?;
    let local_tolerance = source_face_tolerance(placement, tolerance)?;
    let mut part = Part::new(Transform::identity());
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut output = [0.; 11];
    let mut message = [0 as c_char; 512];
    // SAFETY: immutable source and fixed buffers are valid for this synchronous call.
    let status = unsafe { lamynus_occt_brep_face_uv_frame(&part, face_index, uv.as_ptr(), local_tolerance,
        usize::try_from(limits.max_nodes).unwrap_or(usize::MAX), output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    Ok(Some(world_brep_face_frame(output, placement, inverse)?))
}

pub fn try_verified_brep_face_ray_hit(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, witness: FaceWitness, limits: &Limits,
) -> Result<Option<Point3>, KernelError> {
    try_brep_face_ray_hit_inner(brep, face, placement, origin, direction, reference, tolerance, Some(witness), limits)
}

fn try_brep_face_ray_hit_inner(
    brep: &dyn BrepSourceAccess, face: uuid::Uuid, placement: Transform, origin: Point3, direction: Point3,
    reference: Point3, tolerance: f64, witness: Option<FaceWitness>, limits: &Limits,
) -> Result<Option<Point3>, KernelError> {
    admit(brep.validate(limits))?;
    admit(placement.validate())?;
    if !origin.iter().chain(direction.iter()).chain(reference.iter()).all(|v| v.is_finite())
        || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("invalid BRep face ray input".into()));
    }
    if let Some((triangle, deflection)) = &witness {
        if !deflection.is_finite() || *deflection <= 0.0 || triangle.iter().flatten().any(|v| !v.is_finite()) {
            return Err(KernelError::InvalidInput("invalid BRep face witness".into()));
        }
    }
    let face_index = brep.topology().faces.iter().position(|id| *id == face)
        .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
    let face_index = c_int::try_from(face_index)
        .map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    let mut part = Part::new(placement);
    part.source = brep.source().as_ptr();
    part.source_len = brep.source().len();
    let mut output = [0.; 3];
    let mut message = [0 as c_char; 512];
    // SAFETY: immutable source, part, ray and output buffers outlive the synchronous adapter.
    let status = unsafe { lamynus_occt_brep_face_ray_hit(&part, face_index, origin.as_ptr(), direction.as_ptr(),
        reference.as_ptr(), tolerance, witness.as_ref().map_or(std::ptr::null(), |(t, _)| t.as_ptr().cast()),
        witness.as_ref().map_or(0.0, |(_, d)| *d), usize::try_from(limits.max_nodes).unwrap_or(usize::MAX),
        output.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    if !output.iter().all(|v| v.is_finite()) { return Err(KernelError::Failure("invalid BRep face ray output".into())); }
    Ok(Some(output))
}

/// Refine at most eight source-bound faces for one ray and placement. The
/// adapter reconstructs the source once and returns points in input order.
/// Failure on any face rejects the group; callers must check cancellation
/// between groups and revalidate their own source and view context.
pub fn brep_face_ray_hits(
    brep: &dyn BrepSourceAccess, faces: &[uuid::Uuid], placement: Transform, origin: Point3,
    direction: Point3, tolerance: f64, limits: &Limits,
) -> Result<Vec<Point3>, KernelError> {
    Ok(brep_face_ray_hits_fixed(brep, faces, placement, origin, direction, tolerance, limits)?.as_slice().to_vec())
}

/// Inline storage for a bounded face-ray group; no output vector allocation.
pub struct BrepFaceRayHits {
    points: [Point3; 8],
    len: usize,
}
impl BrepFaceRayHits {
    pub fn as_slice(&self) -> &[Point3] { &self.points[..self.len] }
}

/// The fixed-storage form of [`brep_face_ray_hits`], with identical validation.
pub fn brep_face_ray_hits_fixed(
    brep: &dyn BrepSourceAccess, faces: &[uuid::Uuid], placement: Transform, origin: Point3,
    direction: Point3, tolerance: f64, limits: &Limits,
) -> Result<BrepFaceRayHits, KernelError> {
    try_brep_face_ray_hits_fixed(brep, faces, placement, origin, direction, tolerance, limits)?
        .ok_or_else(|| KernelError::InvalidInput("viewport ray misses exact BRep face".into()))
}

/// Return None if any face misses; callers can then refine individually.
pub fn try_brep_face_ray_hits_fixed(
    brep: &dyn BrepSourceAccess, faces: &[uuid::Uuid], placement: Transform, origin: Point3,
    direction: Point3, tolerance: f64, limits: &Limits,
) -> Result<Option<BrepFaceRayHits>, KernelError> {
    admit(brep.validate(limits))?;
    try_brep_face_rays_from_source(brep.source(), brep.topology(), faces, placement, origin, direction, tolerance, None, limits.max_nodes)
}

pub fn try_verified_brep_face_ray_hits_fixed(brep: &dyn BrepSourceAccess, faces: &[uuid::Uuid], witnesses: &[FaceWitness],
    placement: Transform, origin: Point3, direction: Point3, tolerance: f64, limits: &Limits)
    -> Result<Option<BrepFaceRayHits>, KernelError> {
    admit(brep.validate(limits))?;
    try_brep_face_rays_from_source(brep.source(), brep.topology(), faces, placement, origin, direction, tolerance, Some(witnesses), limits.max_nodes)
}

/// Exact face rays from a tracked immutable source lease. The coordinator
/// owns memory admission and the lease proves lifetime, not a remesh mapping.
pub fn try_captured_brep_face_ray_hits_fixed(
    source: &lamynus_core::transaction::CapturedBrepSource, faces: &[uuid::Uuid], placement: Transform,
    origin: Point3, direction: Point3, tolerance: f64,
) -> Result<Option<BrepFaceRayHits>, KernelError> {
    try_brep_face_rays_from_source(source.source(), source.topology(), faces, placement, origin, direction, tolerance, None, u64::MAX)
}

pub fn try_verified_captured_brep_face_ray_hits_fixed(source: &lamynus_core::transaction::CapturedBrepSource,
    faces: &[uuid::Uuid], witnesses: &[FaceWitness], placement: Transform, origin: Point3, direction: Point3,
    tolerance: f64, max_nodes: u64) -> Result<Option<BrepFaceRayHits>, KernelError> {
    try_brep_face_rays_from_source(source.source(), source.topology(), faces, placement, origin, direction, tolerance, Some(witnesses), max_nodes)
}

fn try_brep_face_rays_from_source(
    source: &str, topology: &lamynus_core::brep::BrepTopology, faces: &[uuid::Uuid], placement: Transform,
    origin: Point3, direction: Point3, tolerance: f64, witnesses: Option<&[FaceWitness]>, max_nodes: u64,
) -> Result<Option<BrepFaceRayHits>, KernelError> {
    admit(placement.validate())?;
    if faces.is_empty() || faces.len() > 8
        || !origin.iter().chain(direction.iter()).all(|v| v.is_finite())
        || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("invalid BRep face rays input".into()));
    }
    let mut indices = [0 as c_int; 8];
    let mut triangles = [[[0.; 3]; 3]; 8];
    let mut deflections = [0.; 8];
    if let Some(witnesses) = witnesses {
        if witnesses.len() != faces.len() { return Err(KernelError::InvalidInput("BRep face witness count".into())); }
        for (i, (triangle, deflection)) in witnesses.iter().enumerate() {
            if !deflection.is_finite() || *deflection <= 0.0 || triangle.iter().flatten().any(|v| !v.is_finite()) {
                return Err(KernelError::InvalidInput("invalid BRep face witness".into()));
            }
            triangles[i] = *triangle; deflections[i] = *deflection;
        }
    }
    for (index, face) in faces.iter().enumerate() {
        let face_index = topology.faces.iter().position(|id| id == face)
            .ok_or_else(|| KernelError::InvalidInput("BRep face ID is not in source snapshot".into()))?;
        indices[index] = c_int::try_from(face_index)
            .map_err(|_| KernelError::InvalidInput("BRep face index out of range".into()))?;
    }
    let mut part = Part::new(placement);
    part.source = source.as_ptr();
    part.source_len = source.len();
    let mut output = [[0_f64; 3]; 8];
    let mut message = [0 as c_char; 512];
    // SAFETY: fixed arrays, source and output remain alive for this synchronous call;
    // the adapter is bounded to faces.len() <= 8 and retains no native handle.
    let status = unsafe { lamynus_occt_brep_face_ray_hits(&part, indices.as_ptr(), faces.len(),
        origin.as_ptr(), direction.as_ptr(), tolerance,
        witnesses.map_or(std::ptr::null(), |_| triangles.as_ptr().cast()),
        witnesses.map_or(std::ptr::null(), |_| deflections.as_ptr()), usize::try_from(max_nodes).unwrap_or(usize::MAX),
        output.as_mut_ptr().cast(),
        message.as_mut_ptr(), message.len() as c_int) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    if !output[..faces.len()].iter().flatten().all(|v| v.is_finite()) {
        return Err(KernelError::Failure("invalid BRep face rays output".into()));
    }
    Ok(Some(BrepFaceRayHits { points: output, len: faces.len() }))
}

/// Restrict the exact underlying surfaces of a nonperiodic open BRep shell.
pub fn shrink_face(face: &dyn BrepSourceAccess, deflection_mm: f64, limits: &Limits) -> Result<Brep, KernelError> {
    face.validate(limits).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    let budget = crate::brep::snapshot_budget(limits);
    crate::brep::snapshot_via(deflection_mm, limits, |sink, context, message, capacity| {
        // SAFETY: face storage and callback stay valid throughout the synchronous call.
        unsafe { lamynus_occt_shrink_face(face.source().as_ptr(), face.source().len(), deflection_mm,
            budget.points, budget.nodes, budget.bytes, sink, context, message, capacity) }
    })
}

/// Bounds of the underlying surface (not the trimmed face) of a single BRep face.
pub fn face_underlying_bounds(face: &dyn BrepSourceAccess, limits: &Limits) -> Result<[f64; 4], KernelError> {
    face.validate(limits).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    let mut bounds = [0.; 4]; let mut message = [0 as c_char; 512];
    // SAFETY: source and fixed-size output buffers remain live during the synchronous call.
    let status = unsafe { lamynus_occt_face_underlying_bounds(face.source().as_ptr(), face.source().len(),
        bounds.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status != 0 { return Err(error(status, &message)); }
    Ok(bounds)
}

/// Return the periodic axes of the underlying surface of a single face.
pub fn face_periodicity(face: &dyn BrepSourceAccess, limits: &Limits) -> Result<[bool; 2], KernelError> {
    face.validate(limits).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    let mut axes = [0; 2]; let mut message = [0 as c_char; 512];
    // SAFETY: input and output buffers remain live through the synchronous call.
    let status = unsafe { lamynus_occt_face_periodicity(face.source().as_ptr(), face.source().len(),
        axes.as_mut_ptr(), message.as_mut_ptr(), message.len() as c_int) };
    if status != 0 { return Err(error(status, &message)); }
    Ok([axes[0] != 0, axes[1] != 0])
}

/// Whether every face's underlying surface is eligible for the nonperiodic shrink adapter.
pub fn face_shrink_supported(face: &dyn BrepSourceAccess, limits: &Limits) -> Result<bool, KernelError> {
    face.validate(limits).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    let mut supported = 0; let mut message = [0 as c_char; 512];
    // SAFETY: the immutable input and output buffers remain live through the synchronous call.
    let status = unsafe { lamynus_occt_face_shrink_supported(face.source().as_ptr(), face.source().len(),
        &mut supported, message.as_mut_ptr(), message.len() as c_int) };
    if status != 0 { return Err(error(status, &message)); }
    Ok(supported != 0)
}

/// Split a BRep boundary into connected components, retaining original face seams.
/// Result and components are in world coordinates and own their snapshots.
pub fn split_boundary_by_geometry(
    target: &Geometry, placement: Transform, cutters: &[(&Geometry, Transform)],
    deflection_mm: f64, limits: &Limits,
) -> Result<Vec<Brep>, KernelError> {
    if !matches!(target, Geometry::Brep(_)) || cutters.is_empty() || !deflection_mm.is_finite() || deflection_mm <= 0.0 {
        return Err(KernelError::InvalidInput("invalid boundary split inputs".into()));
    }
    let mut owned = Vec::new();
    let target_parts = parts(target, placement, limits, &mut owned)?;
    let mut tools = Vec::new();
    for (geometry, transform) in cutters {
        if !matches!(geometry, Geometry::Curve(_) | Geometry::Surface(_) | Geometry::Brep(_)) {
            return Err(KernelError::InvalidInput("invalid boundary splitting tool".into()));
        }
        tools.extend(parts(geometry, *transform, limits, &mut owned)?);
        if tools.len() as u64 > limits.max_nodes {
            return Err(KernelError::InvalidInput("boundary splitting tool budget".into()));
        }
    }
    let budget = crate::brep::snapshot_budget(limits);
    let mut count = 0;
    let partition = crate::brep::snapshot_via(deflection_mm, limits, |sink, context, message, capacity| {
        // SAFETY: part arrays and owned data live for the synchronous call.
        unsafe { lamynus_occt_split_boundary_components(target_parts.as_ptr(), tools.as_ptr(), tools.len(),
            &mut count, deflection_mm, budget.points, budget.nodes, budget.bytes, sink, context, message, capacity) }
    })?;
    if count < 2 || count as u64 > limits.max_objects || count as u64 > limits.max_outputs {
        return Err(KernelError::Failure("invalid boundary component count".into()));
    }
    let mut result = Vec::new();
    result.try_reserve_exact(count as usize).map_err(|_| KernelError::Failure("boundary component allocation".into()))?;
    let mut held = partition.validate(limits).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    held.add(lamynus_core::budget::Usage::array::<Brep>(result.capacity())
        .map_err(|e| KernelError::InvalidInput(e.to_string()))?, limits)
        .map_err(|e| KernelError::InvalidInput(e.to_string()))?;
    for index in 0..count {
        let remaining = limits.remaining_after(held).map_err(|e| KernelError::InvalidInput(e.to_string()))?;
        let budget = crate::brep::snapshot_budget(&remaining);
        let piece = crate::brep::snapshot_via(deflection_mm, &remaining, |sink, context, message, capacity| {
            // SAFETY: immutable partition and callback remain live throughout the synchronous call.
            unsafe { lamynus_occt_split_boundary_component(partition.source().as_ptr(), partition.source().len(), index,
                deflection_mm, budget.points, budget.nodes, budget.bytes, sink, context, message, capacity) }
        })?;
        held.add(piece.validate(&remaining).map_err(|e| KernelError::InvalidInput(e.to_string()))?, limits)
            .map_err(|e| KernelError::InvalidInput(e.to_string()))?;
        result.push(piece);
    }
    Ok(result)
}

pub fn distance(
    a: &Geometry,
    at: Transform,
    b: &Geometry,
    bt: Transform,
    limits: &Limits,
) -> Result<Distance, KernelError> {
    distance_with_native_sources(a, at, None, b, bt, None, limits)
}

/// Find a point on one canonical trimmed face within world-space tolerance.
/// The caller owns and admits `source`, and must bind the face index to it.
pub fn point_on_source_face(source: &str, face_index: usize, placement: Transform,
    point: Point3, tolerance: f64, max_nodes: u64) -> Result<Option<Point3>, KernelError> {
    admit(placement.validate())?;
    if source.is_empty() || !source.contains("CASCADE Topology") || !point.iter().all(|v| v.is_finite())
        || !tolerance.is_finite() || tolerance <= 0. {
        return Err(KernelError::InvalidInput("point face witness input".into()));
    }
    let index = c_int::try_from(face_index).map_err(|_| KernelError::InvalidInput("point face index".into()))?;
    let mut part = Part::new(placement);
    part.source = source.as_ptr(); part.source_len = source.len();
    let mut output = [0.; 3]; let mut message = [0 as c_char; 512];
    // SAFETY: borrowed source and all inputs/outputs remain valid through the synchronous adapter call.
    let status = unsafe { lamynus_occt_point_face_witness(&part, index, point.as_ptr(), tolerance,
        usize::try_from(max_nodes).unwrap_or(usize::MAX), output.as_mut_ptr(), message.as_mut_ptr(), 512) };
    if status == 3 { return Ok(None); }
    if status != 0 { return Err(error(status, &message)); }
    let separation = (0..3).map(|i| (output[i] - point[i]).powi(2)).sum::<f64>().sqrt();
    if !separation.is_finite() || separation > tolerance {
        return Err(KernelError::Failure("invalid point face witness".into()));
    }
    Ok(Some(output))
}

/// Measure against exact converted native sources without constructing or
/// retaining viewport geometry. Each override must come from the corresponding
/// native operand. Callers must convert the matching payload and own and admit
/// both source strings through the call; this API does not attest that binding.
pub fn distance_with_native_sources(
    a: &Geometry, at: Transform, a_source: Option<&str>,
    b: &Geometry, bt: Transform, b_source: Option<&str>, limits: &Limits,
) -> Result<Distance, KernelError> {
    fn operand(geometry: &Geometry, transform: Transform, source: Option<&str>, limits: &Limits,
        owned: &mut Vec<Vec<Point3>>) -> Result<Vec<Part>, KernelError> {
        match (geometry, source) {
            (Geometry::NativeBrep(_), Some(source)) => {
                admit(geometry.validate(limits))?;
                admit(transform.validate())?;
                if source.is_empty() || source.len() as u64 > limits.max_bytes || !source.contains("CASCADE Topology") {
                    return Err(KernelError::InvalidInput("native BRep distance source".into()));
                }
                let mut part = Part::new(transform);
                part.source = source.as_ptr();
                part.source_len = source.len();
                Ok(vec![part])
            }
            (_, None) => parts(geometry, transform, limits, owned),
            _ => Err(KernelError::InvalidInput("native BRep distance source mismatch".into())),
        }
    }
    let mut owned = Vec::new();
    let first = operand(a, at, a_source, limits, &mut owned)?;
    let second = operand(b, bt, b_source, limits, &mut owned)?;
    let mut value = 0.;
    let mut points = [[0.; 3]; 2];
    let mut message = [0; 512];
    // SAFETY: borrowed geometry and all owned point buffers remain live; no pointer is retained.
    let status = unsafe {
        lamynus_occt_measure_distance(
            first.as_ptr(),
            first.len(),
            second.as_ptr(),
            second.len(),
            &mut value,
            points.as_mut_ptr(),
            message.as_mut_ptr(),
            512,
        )
    };
    if status != 0 {
        return Err(error(status, &message));
    }
    Ok(Distance {
        millimetres: value,
        points,
    })
}
pub fn edge_length(
    brep: &dyn BrepSourceAccess,
    index: Option<usize>,
    transform: Transform,
    limits: &Limits,
) -> Result<f64, KernelError> {
    edge_length_inner(brep, index, transform, None, limits)
}

pub fn verified_edge_length(brep: &dyn BrepSourceAccess, transform: Transform, segment: [Point3; 2],
    pick_tolerance: f64, segment_tolerance: f64, limits: &Limits) -> Result<f64, KernelError> {
    verified_display_edge_length(brep, transform, &segment, &[[0, 1, 0]], 0,
        pick_tolerance, segment_tolerance, limits)
}

pub fn verified_display_edge_length(brep: &dyn BrepSourceAccess, transform: Transform, points: &[Point3],
    segments: &[[u32; 3]], display_edge: u32,
    pick_tolerance: f64, segment_tolerance: f64, limits: &Limits) -> Result<f64, KernelError> {
    edge_length_inner(brep, None, transform, Some((points, segments, display_edge, pick_tolerance, segment_tolerance)), limits)
}

fn edge_length_inner(brep: &dyn BrepSourceAccess, index: Option<usize>, transform: Transform,
    witness: Option<(&[Point3], &[[u32; 3]], u32, f64, f64)>, limits: &Limits) -> Result<f64, KernelError> {
    admit(brep.validate(limits))?;
    admit(transform.validate())?;
    let index = match index {
        Some(i) if i < brep.topology().edges.len() => {
            c_int::try_from(i).map_err(|_| KernelError::InvalidInput("edge index".into()))?
        }
        Some(_) => return Err(KernelError::InvalidInput("edge index".into())),
        None => -1,
    };
    let mut value = 0.;
    let mut message = [0; 512];
    // SAFETY: all inputs/outputs live through this synchronous scalar operation.
    let status = unsafe {
        lamynus_occt_measure_edge_length(
            brep.source().as_ptr(),
            brep.source().len(),
            index,
            transform.0.as_ptr().cast(),
            witness.as_ref().map_or(std::ptr::null(), |w| w.0.as_ptr()),
            witness.as_ref().map_or(0, |w| w.0.len()),
            witness.as_ref().map_or(std::ptr::null(), |w| w.1.as_ptr()),
            witness.as_ref().map_or(0, |w| w.1.len()),
            witness.as_ref().map_or(0, |w| w.2),
            witness.as_ref().map_or(0., |w| w.3),
            witness.as_ref().map_or(0., |w| w.4),
            usize::try_from(limits.max_points).unwrap_or(usize::MAX),
            usize::try_from(limits.max_nodes).unwrap_or(usize::MAX),
            &mut value,
            message.as_mut_ptr(),
            512,
        )
    };
    if status != 0 {
        return Err(error(status, &message));
    }
    Ok(value)
}
