// SPDX-License-Identifier: LGPL-2.1-or-later
//! Rhino Catmull–Clark sectors. A smooth edge reaching a crease or dart
//! uses the number of faces in that sector to weight the tagged endpoint.
use lamynus_addon_geom::subd::{Poly, edge, sharp};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn refine(input: &Poly, levels: usize, tags: &sharp::Sharpness) -> Poly {
    let mut p = input.clone();
    let mut s = tags.clone();
    for _ in 0..levels {
        let (mut fine, next) = sharp::step(&p, &s);
        if !s.edges.is_empty() {
            let ef = p.edge_faces();
            let mut cuts = BTreeMap::<u32, usize>::new();
            for (&(a, b), faces) in &ef {
                if faces.len() != 2 || s.edges.contains_key(&(a, b)) {
                    *cuts.entry(a).or_default() += 1;
                    *cuts.entry(b).or_default() += 1;
                }
            }
            // Each pair is a face making a connection between two edges at v.
            let mut arcs = BTreeMap::<(u32, u32), Vec<u32>>::new();
            for f in &p.faces {
                for (i, &v) in f.iter().enumerate() {
                    if !cuts.contains_key(&v) {
                        continue;
                    }
                    let a = f[(i + f.len() - 1) % f.len()];
                    let b = f[(i + 1) % f.len()];
                    arcs.entry((v, a)).or_default().push(b);
                    arcs.entry((v, b)).or_default().push(a);
                }
            }
            let mut weights = BTreeMap::<(u32, u32), f64>::new();
            for &(v, w) in arcs.keys() {
                if weights.contains_key(&(v, w)) || cuts[&v] > 2 || s.verts.contains_key(&v) {
                    continue;
                }
                let smooth = |i| {
                    let e = edge(v, i);
                    ef.get(&e).is_some_and(|f| f.len() == 2) && !s.edges.contains_key(&e)
                };
                if !smooth(w) {
                    continue;
                }
                let mut stack = vec![w];
                let mut visited = BTreeSet::new();
                while let Some(u) = stack.pop() {
                    if !visited.insert(u) {
                        continue;
                    }
                    for &n in &arcs[&(v, u)] {
                        if smooth(n) {
                            stack.push(n)
                        }
                    }
                }
                let angle = if cuts[&v] == 1 {
                    std::f64::consts::TAU
                } else {
                    std::f64::consts::PI
                };
                let shift = 0.25 * (angle / (visited.len() + 1) as f64).cos();
                for u in visited {
                    weights.insert((v, u), shift);
                }
            }
            // The ordinary midpoint stencil already accounts for face centres.
            // Only adjust its endpoint weights. With both ends tagged the
            // edge is SmoothX and uses the unmodified stencil for this step.
            for (i, &(a, b)) in ef.keys().enumerate() {
                let (v, w) = match (cuts.contains_key(&a), cuts.contains_key(&b)) {
                    (true, false) => (a, b),
                    (false, true) => (b, a),
                    _ => continue,
                };
                if let Some(&shift) = weights.get(&(v, w)) {
                    let out = &mut fine.verts[p.verts.len() + i];
                    for (j, value) in out.iter_mut().enumerate() {
                        *value += shift * (p.verts[v as usize][j] - p.verts[w as usize][j]);
                    }
                }
            }
        }
        p = fine;
        s = next;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rhino_dart_sector_reweights_only_smooth_edges() {
        // A closed tetrahedron with one hard feature edge forms two darts.
        let p = Poly {
            verts: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
            faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![0, 3, 2], vec![1, 2, 3]],
        };
        let s = sharp::Sharpness::hard([edge(0, 1)]);
        let plain = sharp::step(&p, &s).0;
        let fine = refine(&p, 1, &s);
        let index =
            |e| p.verts.len() + p.edge_faces().keys().position(|other| *other == e).unwrap();
        assert_eq!(fine.faces, plain.faces);
        assert_eq!(fine.verts[index(edge(0, 1))], [0.5, 0., 0.]);
        let i = index(edge(0, 2));
        assert!((fine.verts[i][1] - plain.verts[i][1] - 0.125).abs() < 1e-12);
        assert_eq!(
            fine.verts[index(edge(2, 3))],
            plain.verts[index(edge(2, 3))]
        );
    }
}
