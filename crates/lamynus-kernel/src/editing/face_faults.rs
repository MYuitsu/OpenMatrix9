// SPDX-License-Identifier: LGPL-2.1-or-later
//! Face-level Boolean diagnostics for structurally readable OCCT bodies.
use super::*;
unsafe extern "C" {
    fn lamynus_occt_face_faults(
        source: *const u8,
        length: usize,
        faults: *mut u8,
        count: usize,
        unresolved: *mut c_int,
        message: *mut c_char,
        capacity: c_int,
    ) -> c_int;
}
#[derive(Debug)]
pub struct Report {
    pub faces: Vec<(usize, String)>,
    pub unresolved: bool,
}
impl Report {
    pub fn clean(&self) -> bool {
        self.faces.is_empty() && !self.unresolved
    }
}
pub fn inspect(body: &dyn BrepSourceAccess, limits: &Limits) -> Result<Report, EditingError> {
    let m = checked_brep(body, limits)?;
    if m.faces == 0 || m.faces != body.topology().faces.len() {
        return Err(EditingError::Invalid("face table".into()));
    }
    if m.faces > 4096 || m.edges > 16384 {
        return Err(EditingError::Budget("surface diagnostics".into()));
    }
    let mut flags = vec![0u8; m.faces];
    let mut unresolved = 0;
    let mut message = [0 as c_char; 512];
    let source = body.source();
    // SAFETY: all Rust-owned buffers are live for the synchronous call.
    // The adapter validates the count before writing a byte for each face.
    let status = unsafe {
        lamynus_occt_face_faults(
            source.as_ptr(),
            source.len(),
            flags.as_mut_ptr(),
            flags.len(),
            &mut unresolved,
            message.as_mut_ptr(),
            message.len() as c_int,
        )
    };
    if status != 0 {
        let bytes = message
            .into_iter()
            .take_while(|&ch| ch != 0)
            .map(|ch| ch as u8)
            .collect::<Vec<_>>();
        return Err(EditingError::Kernel(
            String::from_utf8_lossy(&bytes).into_owned(),
        ));
    }
    let mut faces = vec![];
    for (i, bits) in flags.into_iter().enumerate() {
        if bits == 0 {
            continue;
        }
        let labels = [
            (1, "self-intersection"),
            (2, "small edge"),
            (4, "non-recoverable face"),
            (8, "invalid curve on surface"),
        ];
        let info = labels
            .iter()
            .filter_map(|(bit, label)| (bits & bit != 0).then_some(*label))
            .collect::<Vec<_>>()
            .join(", ");
        faces.push((i, info));
    }
    Ok(Report {
        faces,
        unresolved: unresolved != 0,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flagged_faces_only_crossing_panels_are_extracted() {
        let l = Limits::default();
        let mut faces = vec![];
        for ([x, y], [u, v]) in [
            ([-3., 0.], [3., 0.]),
            ([3., 0.], [0., 3.]),
            ([0., 3.], [0., -3.]),
        ] {
            let (dx, dy): (f64, f64) = (u - x, v - y);
            let w = dx.hypot(dy);
            let s = lamynus_core::surface_kernel::plane(
                [x, y, 0.],
                [dx / w, dy / w, 0.],
                [0., 0., 1.],
                w,
                3.,
                &l,
            )
            .unwrap();
            faces.push(
                crate::measurement::surface_to_face(
                    &s,
                    lamynus_core::geometry::Transform::identity(),
                    0.05,
                    &l,
                )
                .unwrap(),
            );
        }
        let b = sew_many(&faces, 0.001, 0.05, &l).unwrap();
        let health = inspect(&b, &l).unwrap();
        eprintln!("{health:?}");
        assert_eq!(health.faces.len(), 2);
        let ids = health.faces.iter().map(|(i, _)| *i).collect::<Vec<_>>();
        for i in &ids {
            let f = extract_face(&b, *i, 0.05, &l).unwrap();
            assert!((measure(&f, &l).unwrap().area_mm2 - 18.).abs() < 1e-6);
        }
        let rest = remove_faces(&b, &ids, 0.05, &l).unwrap();
        assert!(inspect(&rest, &l).unwrap().clean());
        assert_eq!(measure(&rest, &l).unwrap().faces, 1);
        assert_eq!(measure(&b, &l).unwrap().faces, 3);
    }
}
