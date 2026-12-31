// SPDX-License-Identifier: LGPL-2.1-or-later
//! Join and unjoin only picked edge uses. The display supplies a geometric
//! witness. Native map order alone is insufficient for a user selection.
use super::*;
use std::collections::BTreeSet;
type Result<T> = std::result::Result<T, EditingError>;

#[derive(Clone, Copy)]
pub struct Pick {
    pub segment: [Point3; 2],
    pub deflection: f64,
    pub endpoint_tolerance: f64,
}
impl Pick {
    fn packed(self) -> Result<[f64; 8]> {
        let [a, b] = self.segment;
        positive(self.deflection, "witness deviation")?;
        positive(self.endpoint_tolerance, "witness tolerance")?;
        if a == b || !a.into_iter().chain(b).all(f64::is_finite) {
            return Err(EditingError::Invalid("edge witness".into()));
        }
        Ok([
            a[0],
            a[1],
            a[2],
            b[0],
            b[1],
            b[2],
            self.deflection,
            self.endpoint_tolerance,
        ])
    }
}
pub fn join(
    a: &dyn BrepSourceAccess,
    b: &dyn BrepSourceAccess,
    picks: [Pick; 2],
    tolerance: f64,
    deflection: f64,
    limits: &Limits,
) -> Result<Brep> {
    let packed = [picks[0].packed()?, picks[1].packed()?];
    let result = sew_picked(
        a,
        b,
        false,
        true,
        Some(packed),
        tolerance,
        deflection,
        limits,
    )?;
    let m = measure(&result, limits)?;
    if m.shells != 1 || m.faces != a.topology().faces.len() + b.topology().faces.len() {
        return Err(EditingError::Invalid(
            "selected edges did not make one shell".into(),
        ));
    }
    Ok(result)
}

unsafe extern "C" {
    fn lamynus_occt_unjoin_component(
        source: *const u8,
        len: usize,
        cuts: *const c_int,
        witnesses: *const f64,
        count: usize,
        component: *const c_int,
        face_count: usize,
        deflection: f64,
        max_points: usize,
        max_nodes: usize,
        max_bytes: usize,
        sink: NativeSink,
        context: *mut c_void,
        message: *mut c_char,
        capacity: c_int,
    ) -> c_int;
}
pub fn unjoin(
    source: &dyn BrepSourceAccess,
    picks: &[(usize, Pick)],
    deflection: f64,
    limits: &Limits,
) -> Result<Vec<Brep>> {
    let deflection = checked_deflection(deflection)?;
    let initial = checked_brep(source, limits)?;
    let topo = source.topology();
    if picks.is_empty()
        || picks.len() > initial.edges
        || initial.edges != topo.edges.len()
        || initial.faces != topo.faces.len()
    {
        return Err(EditingError::Invalid("unjoin topology".into()));
    }
    if picks.len().saturating_mul(initial.edges) > 2_000_000 {
        return Err(EditingError::Budget("unjoin witness checks".into()));
    }
    let indices = picks.iter().map(|p| p.0).collect::<Vec<_>>();
    let cuts = edge_table(&indices, initial.edges)?;
    let set: BTreeSet<_> = indices.iter().copied().collect();
    if set.len() != cuts.len() {
        return Err(EditingError::Invalid("duplicate unjoin edge".into()));
    }
    let witnesses = picks
        .iter()
        .map(|p| p.1.packed())
        .collect::<Result<Vec<_>>>()?;
    let mut owners = vec![Vec::new(); initial.edges];
    for &[f, e] in &topo.face_edges {
        if f as usize >= initial.faces || e as usize >= initial.edges {
            return Err(EditingError::Invalid("unjoin adjacency".into()));
        }
        owners[e as usize].push(f as usize);
    }
    let mut graph = vec![Vec::new(); initial.faces];
    for (i, faces) in owners.iter().enumerate() {
        if set.contains(&i) {
            if faces.len() != 2 || faces[0] == faces[1] {
                return Err(EditingError::Invalid(
                    "cannot unjoin a seam or naked edge".into(),
                ));
            }
        } else if let [a, b] = faces[..] {
            graph[a].push(b);
            graph[b].push(a);
        } else if faces.len() != 1 {
            return Err(EditingError::Invalid("non-manifold edge".into()));
        }
    }
    let mut seen = vec![false; initial.faces];
    let mut parts = Vec::new();
    for start in 0..initial.faces {
        if seen[start] {
            continue;
        }
        let mut stack = vec![start];
        let mut part = vec![];
        while let Some(f) = stack.pop() {
            if std::mem::replace(&mut seen[f], true) {
                continue;
            }
            part.push(i32::try_from(f).map_err(|_| EditingError::Budget("face index".into()))?);
            stack.extend_from_slice(&graph[f]);
        }
        part.sort_unstable();
        parts.push(part);
    }
    if parts.len() as u64 > limits.max_outputs
        || parts
            .len()
            .saturating_mul(picks.len())
            .saturating_mul(initial.edges)
            > 2_000_000
    {
        return Err(EditingError::Budget("unjoin output components".into()));
    }
    let budget = snapshot_budget(limits);
    let mut results = vec![];
    let mut area = 0.;
    let mut naked = 0;
    let mut edge_count = 0;
    for part in parts {
        let body = snapshot_via(deflection, limits, |sink, context, message, capacity| {
            // SAFETY: The two arrays have cuts.len() entries. The component
            // contains checked face indices. All buffers live through the call.
            unsafe {
                lamynus_occt_unjoin_component(
                    source.source().as_ptr(),
                    source.source().len(),
                    cuts.as_ptr(),
                    witnesses.as_ptr().cast(),
                    cuts.len(),
                    part.as_ptr(),
                    part.len(),
                    deflection,
                    budget.points,
                    budget.nodes,
                    budget.bytes,
                    sink,
                    context,
                    message,
                    capacity,
                )
            }
        })?;
        let m = measure(&body, limits)?;
        if m.faces != part.len() {
            return Err(EditingError::Kernel("unjoin lost a face".into()));
        }
        area += m.area_mm2;
        naked += m.naked_edges;
        edge_count += m.edges;
        results.push(body);
    }
    if edge_count != initial.edges + cuts.len()
        || naked != initial.naked_edges + 2 * cuts.len()
        || (area - initial.area_mm2).abs() > initial.area_mm2.max(1.) * 1e-7
    {
        return Err(EditingError::Kernel(
            "unjoin changed unrelated boundaries or area".into(),
        ));
    }
    Ok(results)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::creation::{Primitive, primitive};
    fn witness(b: &Brep, i: usize) -> (usize, Pick) {
        let (a, z) = edge_endpoints(b, i).unwrap();
        (
            i,
            Pick {
                segment: [a, z],
                deflection: 0.01,
                endpoint_tolerance: 1e-6,
            },
        )
    }
    #[test]
    fn selected_edges_unjoin_box_one_and_four() {
        let limits = Limits::default();
        let body = primitive(
            Primitive::Box {
                x_mm: 4.,
                y_mm: 6.,
                z_mm: 8.,
            },
            0.05,
            &limits,
        )
        .unwrap();
        let cuts = body
            .topology()
            .face_edges
            .iter()
            .filter(|p| p[0] == 0)
            .map(|p| witness(&body, p[1] as usize))
            .collect::<Vec<_>>();
        assert_eq!(cuts.len(), 4);
        let opened = unjoin(&body, &cuts[..1], 0.05, &limits).unwrap();
        assert_eq!(opened.len(), 1);
        let m = measure(&opened[0], &limits).unwrap();
        assert_eq!(
            (m.faces, m.edges, m.naked_edges, m.closed),
            (6, 13, 2, false)
        );
        let separated = unjoin(&body, &cuts, 0.05, &limits).unwrap();
        assert_eq!(separated.len(), 2);
        assert_eq!(measure(&separated[0], &limits).unwrap().faces, 1);
        assert_eq!(measure(&separated[1], &limits).unwrap().faces, 5);
        assert!(unjoin(&body, &[(cuts[0].0, cuts[1].1)], 0.05, &limits).is_err());
        assert!(measure(&body, &limits).unwrap().closed);
    }
    #[test]
    fn selected_edges_partial_overlap_and_periodic_seam() {
        let limits = Limits::default();
        let face = |x, y| {
            let s = lamynus_core::surface_kernel::plane(
                [x, y, 0.],
                [1., 0., 0.],
                [0., 1., 0.],
                4.,
                6.,
                &limits,
            )
            .unwrap();
            crate::measurement::surface_to_face(
                &s,
                lamynus_core::geometry::Transform::identity(),
                0.05,
                &limits,
            )
            .unwrap()
        };
        let a = face(0., 0.);
        let b = face(4.02, 2.);
        let p = |x| Pick {
            segment: [[x, 3., 0.], [x, 4., 0.]],
            deflection: 0.01,
            endpoint_tolerance: 1e-6,
        };
        let partial = join(&a, &b, [p(4.), p(4.02)], 0.021, 0.05, &limits).unwrap();
        let m = measure(&partial, &limits).unwrap();
        assert_eq!((m.faces, m.edges, m.naked_edges), (2, 9, 8));
        let cylinder = primitive(
            Primitive::Cylinder {
                radius_mm: 2.,
                height_mm: 6.,
            },
            0.05,
            &limits,
        )
        .unwrap();
        let uses = &cylinder.topology().face_edges;
        let [_, seam] = *uses
            .iter()
            .find(|pair| uses.iter().filter(|p| p == pair).count() == 2)
            .unwrap();
        let selected = witness(&cylinder, seam as usize);
        let error = unjoin(&cylinder, &[selected], 0.05, &limits).unwrap_err();
        assert!(error.to_string().contains("seam"));
    }
    #[test]
    fn selected_edges_sew_only_picked_pair() {
        let limits = Limits::default();
        let face = |x| {
            let s = lamynus_core::surface_kernel::plane(
                [x, 0., 0.],
                [1., 0., 0.],
                [0., 1., 0.],
                4.,
                6.,
                &limits,
            )
            .unwrap();
            crate::measurement::surface_to_face(
                &s,
                lamynus_core::geometry::Transform::identity(),
                0.05,
                &limits,
            )
            .unwrap()
        };
        let p = |x| Pick {
            segment: [[x, 1., 0.], [x, 5., 0.]],
            deflection: 0.01,
            endpoint_tolerance: 1e-6,
        };
        for gap in [0., 0.02] {
            let (a, b) = (face(0.), face(4. + gap));
            let body = join(&a, &b, [p(4.), p(4. + gap)], 0.021, 0.05, &limits).unwrap();
            let m = measure(&body, &limits).unwrap();
            assert_eq!((m.faces, m.edges, m.naked_edges), (2, 7, 6));
            assert!(join(&a, &b, [p(0.), p(4. + gap)], 0.021, 0.05, &limits).is_err());
        }
    }
}
