// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{brep::topology_mapping::{Incidence, Manifest, decode_source_hint, encode_source_hint, match_manifests}, budget::Limits};

#[test]
fn source_hint_requires_fresh_matching_and_rejects_corruption() {
    let faces = [[1; 32], [2; 32]];
    let edges = [[3; 32], [4; 32]];
    let vertices = [[5; 32], [6; 32]];
    let face_edges = [Incidence { parent: 0, child: 0, orientation: 0 }, Incidence { parent: 1, child: 1, orientation: 1 }];
    let edge_vertices = [Incidence { parent: 0, child: 0, orientation: 0 }, Incidence { parent: 1, child: 1, orientation: 1 }];
    let source = Manifest { source_sha256: [9; 32], kernel: "current", faces: &faces, edges: &edges, vertices: &vertices,
        face_edges: &face_edges, edge_vertices: &edge_vertices };
    let limits = Limits::default();
    let bytes = encode_source_hint(&source, &limits, |_, _| Ok(())).unwrap();
    let hint = decode_source_hint(&bytes, &limits, |_, _| Ok(())).unwrap();
    let mapping = match_manifests(&hint.manifest("current"), &source, &limits).unwrap();
    assert_eq!(mapping.faces(), [0, 1]);
    assert_eq!(mapping.edges(), [0, 1]);
    assert_eq!(mapping.vertices(), [0, 1]);
    assert!(decode_source_hint(&bytes[..bytes.len()-1], &limits, |_, _| Ok(())).is_err());
    let mut corrupt = bytes.clone();
    *corrupt.last_mut().unwrap() = 4;
    assert!(decode_source_hint(&corrupt, &limits, |_, _| Ok(())).is_err());
    let mut corrupt = bytes.clone();
    corrupt[60] ^= 1;
    let altered = decode_source_hint(&corrupt, &limits, |_, _| Ok(())).unwrap();
    assert!(match_manifests(&altered.manifest("current"), &source, &limits).is_err());
    let mut budget = limits;
    budget.max_nodes = 1;
    assert!(decode_source_hint(&bytes, &budget, |_, _| Ok(())).is_err());
    budget = limits; budget.max_bytes = 8;
    assert!(encode_source_hint(&source, &budget, |_, _| Ok(())).is_err());
    assert!(decode_source_hint(&bytes, &limits, |_, _| Err(lamynus_core::Error::Canceled)).is_err());
}
