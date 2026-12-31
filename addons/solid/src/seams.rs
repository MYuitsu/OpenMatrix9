// SPDX-License-Identifier: LGPL-2.1-or-later
//! Match the subdivisions on both sides of a BSP cut. Only existing
//! boundary vertices can split a free edge. Actual gaps remain visible.
use lamynus_addon_abi::session::{add, dot, norm, scale, sub};
use lamynus_addon_geom::mesh::Mesh;
use std::collections::HashMap;

pub(super) fn conform(mesh: &mut Mesh) {
    const EPS: f64 = 1e-7;
    let edge = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut counts = HashMap::new();
    for t in &mesh.triangles {
        for i in 0..3 {
            *counts.entry(edge(t[i], t[(i + 1) % 3])).or_insert(0usize) += 1;
        }
    }
    counts.retain(|_, n| *n == 1);
    if counts.is_empty() {
        return;
    }
    let mut ids: Vec<_> = counts.keys().flat_map(|&(a, b)| [a, b]).collect();
    ids.sort_unstable();
    ids.dedup();
    // Search the shortest coordinate interval among the three sorted lists.
    let ordered: [Vec<u32>; 3] = std::array::from_fn(|axis| {
        let mut sorted = ids.clone();
        sorted.sort_by(|&a, &b| {
            mesh.vertices[a as usize][axis].total_cmp(&mesh.vertices[b as usize][axis])
        });
        sorted
    });
    let mut ring = Vec::new();
    let mut splits = Vec::new();
    let mut faces = Vec::with_capacity(mesh.triangles.len());
    for &face in &mesh.triangles {
        ring.clear();
        for i in 0..3 {
            let (a, b) = (face[i], face[(i + 1) % 3]);
            ring.push(a);
            if !counts.contains_key(&edge(a, b)) {
                continue;
            }
            let (p, q) = (mesh.vertices[a as usize], mesh.vertices[b as usize]);
            let dir = sub(q, p);
            let len2 = dot(dir, dir);
            if len2 <= EPS * EPS {
                continue;
            }
            let mut candidates = ids.as_slice();
            for (axis, sorted) in ordered.iter().enumerate() {
                let lo = p[axis].min(q[axis]) - EPS;
                let hi = p[axis].max(q[axis]) + EPS;
                let first = sorted.partition_point(|&v| mesh.vertices[v as usize][axis] < lo);
                let end = sorted.partition_point(|&v| mesh.vertices[v as usize][axis] <= hi);
                if end - first < candidates.len() {
                    candidates = &sorted[first..end];
                }
            }
            splits.clear();
            for &id in candidates {
                if face.contains(&id) {
                    continue;
                }
                let offset = sub(mesh.vertices[id as usize], p);
                let t = dot(offset, dir) / len2;
                if t > 0. && t < 1. && norm(sub(offset, scale(dir, t))) <= EPS {
                    splits.push((t, id));
                }
            }
            splits.sort_by(|a, b| a.0.total_cmp(&b.0));
            ring.extend(splits.iter().map(|&(_, id)| id));
        }
        if ring.len() == 3 {
            faces.push(face);
            continue;
        }
        // The centre stays on the original triangle even when more than one
        // edge needs a split. Preserve winding on all new triangles.
        let [p, q, r] = face.map(|v| mesh.vertices[v as usize]);
        let center = mesh.vertices.len() as u32;
        mesh.vertices.push(scale(add(add(p, q), r), 1. / 3.));
        for i in 0..ring.len() {
            faces.push([ring[i], ring[(i + 1) % ring.len()], center]);
        }
    }
    mesh.triangles = faces;
}

#[test]
fn split_at_two_midpoints_without_sealing_a_missing_face() {
    let mut m = lamynus_addon_geom::mesh::cuboid([0.; 3], [2.; 3]);
    let [a, b, c] = m.triangles.pop().unwrap();
    let p = m.vertices.len() as u32;
    let q = p + 1;
    let [x, y, z] = [a, b, c].map(|i| m.vertices[i as usize]);
    m.vertices
        .extend([scale(add(x, y), 0.5), scale(add(y, z), 0.5)]);
    m.triangles.extend([[a, p, c], [p, b, q], [p, q, c]]);
    assert!(!m.is_closed());
    conform(&mut m);
    assert!(m.is_closed());
    assert!((m.volume().abs() - 8.).abs() < 1e-9);
    let saved = m.triangles.clone();
    conform(&mut m);
    assert_eq!(m.triangles, saved);
    m.triangles.pop();
    conform(&mut m);
    assert!(!m.is_closed());
}
