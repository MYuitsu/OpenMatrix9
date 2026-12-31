// SPDX-License-Identifier: LGPL-2.1-or-later
//! Focused conversion test for a real 3DM ON_Brep payload (native inventory).
//! Run with:
//! `LAMYNUS_BREP_3DM_PAYLOAD=<payload.bin> cargo test -p lamynus-kernel --features 3dm-brep --test brep_3dm -- --ignored`
use lamynus_core::budget::Limits;
use lamynus_kernel::brep::{from_3dm, source_volume, to_3dm};

// remove_face returns one shell. Determine admissibility from the original
// adjacency before asking the kernel to edit anything.
fn connected_after_removal(topology: &lamynus_core::brep::BrepTopology, skip: usize) -> bool {
    let mut neighbors = vec![Vec::new(); topology.edges.len()];
    let mut incident = vec![Vec::new(); topology.faces.len()];
    for &[face, edge] in &topology.face_edges {
        if face as usize != skip {
            neighbors[edge as usize].push(face as usize);
            incident[face as usize].push(edge as usize);
        }
    }
    let mut pending = vec![usize::from(skip == 0)];
    let mut seen = vec![false; topology.faces.len()];
    while let Some(face) = pending.pop() {
        if std::mem::replace(&mut seen[face], true) { continue; }
        for &edge in &incident[face] {
            pending.extend(neighbors[edge].iter().copied());
        }
    }
    seen.into_iter().filter(|&visited| visited).count() + 1 == topology.faces.len()
}

/// External archive-50 ON_Brep payloads, one multi-face solid per .bin file.
/// Exercise actual topology edits on detached results without changing inputs.
#[test]
#[ignore = "requires LAMYNUS_BREP_SOLID_CORPUS and the OCCT runtime"]
fn imported_solids_support_face_edits_and_native_roundtrip() {
    check_face_edits("LAMYNUS_BREP_SOLID_CORPUS", true);
}

#[test]
#[ignore = "requires LAMYNUS_BREP_OPEN_CORPUS and the OCCT runtime"]
fn imported_shells_support_face_edits_and_native_roundtrip() {
    check_face_edits("LAMYNUS_BREP_OPEN_CORPUS", false);
}

fn check_face_edits(variable: &str, closed: bool) {
    let dir = std::env::var_os(variable).unwrap();
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "bin"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let limits = Limits::default();
    let mut successes = 0;
    let mut disconnected = 0;
    for (index, path) in files.iter().enumerate() {
        let input = std::fs::read(path).unwrap();
        let mut check = || -> Result<(), Box<dyn std::error::Error>> {
            let body = from_3dm(&input, 0.001, 0.01, &limits)?;
            let count = body.topology().faces.len();
            assert!(count > 1);
            if closed {
                let volume = source_volume(&body, &limits)?;
                assert!(volume.is_finite() && volume > 0.);
            } else {
                assert!(!body.display().triangles.is_empty());
                let health = lamynus_kernel::editing::geometry_health(&body, &limits)?;
                assert!(health.valid && !health.closed && health.solids == 0 && health.naked_edges > 0);
            }
            let face = lamynus_kernel::editing::extract_face(&body, 0, 0.01, &limits)
                .map_err(|e| format!("extract face: {e:?}"))?;
            let selected = (0..count).find(|&f| connected_after_removal(body.topology(), f))
                .expect("connected remainder");
            if selected != 0 {
                assert!(matches!(lamynus_kernel::editing::remove_face(&body, 0, 0.01, &limits),
                    Err(lamynus_kernel::editing::EditingError::Invalid(_))));
                disconnected += 1;
            }
            let rest = lamynus_kernel::editing::remove_face(&body, selected, 0.01, &limits)
                .map_err(|e| format!("remove face: {e:?}"))?;
            assert_eq!(face.topology().faces.len(), 1);
            assert_eq!(rest.topology().faces.len(), count - 1);
            assert_eq!(body.topology().faces.len(), count);
            let saved = to_3dm(&body, 0.001, &limits)?;
            let again = from_3dm(&saved.payload, 0.001, 0.01, &limits)?;
            assert_eq!(again.topology().faces.len(), count);
            if closed {
                assert!(source_volume(&again, &limits)? > 0.);
            } else {
                let health = lamynus_kernel::editing::geometry_health(&again, &limits)?;
                assert!(health.valid && !health.closed && health.solids == 0 && health.naked_edges > 0);
            }
            Ok(())
        };
        match check() {
            Ok(()) => successes += 1,
            Err(error) => eprintln!("BRep {index}: {error}"),
        }
    }
    eprintln!("Face edits and native roundtrip passed for {successes}/{} BReps, {disconnected} disconnected removals refused", files.len());
    assert_eq!(successes, files.len());
}

#[test]
#[ignore = "requires LAMYNUS_BREP_3DM_PAYLOAD and the OCCT runtime"]
fn on_brep_payload_becomes_editable_occt_and_round_trips() {
    let path = std::env::var_os("LAMYNUS_BREP_3DM_PAYLOAD").expect("LAMYNUS_BREP_3DM_PAYLOAD");
    let payload = std::fs::read(&path).expect("read payload");
    let limits = Limits::default();
    let brep = from_3dm(&payload, 0.001, 0.01, &limits).expect("convert 3DM BRep");
    assert!(brep.source().contains("CASCADE Topology"));
    assert!(!brep.display().points.is_empty());
    assert!(!brep.display().triangles.is_empty());
    let volume = source_volume(&brep, &limits).expect("OCCT volume");
    assert!(volume.is_finite() && volume >= 0.0);
    let native = to_3dm(&brep, 0.001, &limits).expect("export ON_Brep payload");
    assert!(!native.payload.is_empty());
    assert!(native.crc != 0);
    let again = from_3dm(&native.payload, 0.001, 0.01, &limits).expect("reconverted payload");
    assert_eq!(brep.display().points.len(), again.display().points.len());
    assert_eq!(brep.display().triangles.len(), again.display().triangles.len());
}
