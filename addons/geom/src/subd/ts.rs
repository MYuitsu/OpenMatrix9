// SPDX-License-Identifier: LGPL-2.1-or-later
//! TSClay cage edits in the manner of T-Splines (own code, Catmull–Clark cages): Thicken
//! with optional rim creases, Unweld, Insert Point, Slide, Merge, Flatten, Make Uniform,
//! Extrude Along Curve, and carrying crease sharpness from a cage to an edited copy of it.
use super::sharp::Sharpness;
use super::{Edge, Poly, edge, vertex_normals};
use crate::path::Path;
use lamynus_addon_abi::session::{Vec3, add, cross, dist, dot, norm, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet, HashMap};

// ---- carrying creases through an edit -------------------------------------------------------

/// How the vertices of an edited cage relate to the cage before the edit.
#[derive(Debug, Clone, PartialEq)]
pub enum Carry {
    /// Vertex `i` of the old cage is vertex `i` of the new one (it may have moved); new
    /// vertices come after. `copies` lists `(old, new)` vertices that duplicate an old one
    /// (an extruded or thickened copy): creases between originals are repeated between their
    /// copies where those are joined by an edge.
    Index(Vec<(u32, u32)>),
    /// Vertices were renumbered (weld, symmetry, delete): creases are found again by position.
    Position,
    /// Symmetry through the plane at `origin` with unit `normal`: creases on the kept side
    /// (`normal` side) are found again by position and repeated on their mirror image.
    Mirror(Vec3, Vec3),
}

fn pos_key(v: Vec3) -> [i64; 3] {
    [
        (v[0] * 1e5).round() as i64,
        (v[1] * 1e5).round() as i64,
        (v[2] * 1e5).round() as i64,
    ]
}

/// The sharpness of `old` moved onto `new`.
pub fn carry(old: &Poly, s: &Sharpness, new: &Poly, how: &Carry) -> Sharpness {
    let mut out = Sharpness::default();
    if s.is_empty() {
        return out;
    }
    if let Carry::Mirror(o, n) = how {
        let side = |v: u32| dot(sub(old.verts[v as usize], *o), *n) >= -1e-6;
        let kept = Sharpness {
            edges: s.edges.iter().filter(|(e, _)| side(e.0) && side(e.1)).map(|(e, k)| (*e, *k)).collect(),
            verts: s.verts.iter().filter(|(v, _)| side(**v)).map(|(v, k)| (*v, *k)).collect(),
        };
        let mut mirrored = old.clone();
        for v in &mut mirrored.verts {
            *v = sub(*v, scale(*n, 2.0 * dot(sub(*v, *o), *n)));
        }
        let mut a = carry(old, &kept, new, &Carry::Position);
        let b = carry(&mirrored, &kept, new, &Carry::Position);
        a.edges.extend(b.edges);
        a.verts.extend(b.verts);
        return a;
    }
    let ef = new.edge_faces();
    let has = |e: &Edge| ef.contains_key(e);
    match how {
        Carry::Index(copies) => {
            let n_old = old.verts.len() as u32;
            let mut dup: HashMap<u32, Vec<u32>> = HashMap::new();
            for &(a, b) in copies {
                dup.entry(a).or_default().push(b);
            }
            let with = |v: u32| -> Vec<u32> {
                let mut l = vec![v];
                l.extend(dup.get(&v).into_iter().flatten().copied());
                l
            };
            // New vertices next to each vertex (to find an edge that was split).
            let mut around: HashMap<u32, Vec<u32>> = HashMap::new();
            for e in ef.keys() {
                if e.1 >= n_old && e.0 < n_old {
                    around.entry(e.0).or_default().push(e.1);
                }
                if e.0 >= n_old && e.1 < n_old {
                    around.entry(e.1).or_default().push(e.0);
                }
            }
            for (&e, &k) in &s.edges {
                if e.1 as usize >= new.verts.len() {
                    continue;
                }
                let mut found = false;
                for a in with(e.0) {
                    for b in with(e.1) {
                        if has(&edge(a, b)) {
                            out.edges.insert(edge(a, b), k);
                            found = true;
                        }
                    }
                }
                if found {
                    continue;
                }
                // Split by a new vertex on the edge (Divide, Split Sides, Insert Point, Knife).
                let (pa, pb) = (new.verts[e.0 as usize], new.verts[e.1 as usize]);
                let l = dist(pa, pb).max(1e-12);
                for &m in around.get(&e.0).into_iter().flatten() {
                    let pm = new.verts[m as usize];
                    let on = (dist(pa, pm) + dist(pm, pb) - l).abs() < 1e-6 * l;
                    if on && has(&edge(m, e.1)) {
                        out.edges.insert(edge(e.0, m), k);
                        out.edges.insert(edge(m, e.1), k);
                    }
                }
            }
            for (&v, &k) in &s.verts {
                for w in with(v) {
                    if (w as usize) < new.verts.len() {
                        out.verts.insert(w, k);
                    }
                }
            }
        }
        Carry::Position | Carry::Mirror(..) => {
            let mut by_pos: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
            for (i, v) in new.verts.iter().enumerate() {
                by_pos.entry(pos_key(*v)).or_default().push(i as u32);
            }
            let at = |v: u32| by_pos.get(&pos_key(old.verts[v as usize])).cloned().unwrap_or_default();
            for (&e, &k) in &s.edges {
                for a in at(e.0) {
                    for b in at(e.1) {
                        if has(&edge(a, b)) {
                            out.edges.insert(edge(a, b), k);
                        }
                    }
                }
            }
            for (&v, &k) in &s.verts {
                for w in at(v) {
                    out.verts.insert(w, k);
                }
            }
        }
    }
    out
}

// ---- Thicken ---------------------------------------------------------------------------------

/// Which way Thicken grows the cage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    /// Along the face normals (the surface stays where it is).
    Normal,
    /// Against the normals.
    Reverse,
    /// Half each way (the surface becomes the middle).
    Both,
}

/// A thickened cage: two layers `t` apart joined along the open borders by a wall of quads.
/// The creases of `s` are repeated on both layers. With `crease_edges` both rims are
/// creased (and the open corners kept), so the subdivided border is square; without, the wall
/// is smooth and the subdivided border comes out rounded.
pub fn thicken(p: &Poly, s: &Sharpness, t: f64, dir: Direction, crease_edges: bool) -> (Poly, Sharpness) {
    // Offsets along the vertex normals, lengthened where smoothing pulls a curved cage in, so
    // the smooth result (not only the cage) is about `t` thick: subdivision is linear, so the
    // normals taken through a few smoothing steps say how much of each offset survives.
    let n0 = vertex_normals(p);
    let field = super::sharp::subdivide(
        &Poly {
            verts: n0.clone(),
            faces: p.faces.clone(),
        },
        2,
        s,
    );
    let n: Vec<Vec3> = n0
        .iter()
        .enumerate()
        .map(|(v, nn)| {
            let kept = dot(field.verts[v], *nn);
            let k = if kept > 1e-6 { (1.0 / kept).clamp(1.0, 1.5) } else { 1.0 };
            scale(*nn, k)
        })
        .collect();
    let k = p.verts.len() as u32;
    let (a_off, b_off) = match dir {
        Direction::Normal => (0.0, t),
        Direction::Reverse => (0.0, -t),
        Direction::Both => (-t / 2.0, t / 2.0),
    };
    let mut out = Poly {
        verts: p.verts.iter().zip(&n).map(|(v, nn)| add(*v, scale(*nn, a_off))).collect(),
        faces: Vec::new(),
    };
    out.verts
        .extend(p.verts.iter().zip(&n).map(|(v, nn)| add(*v, scale(*nn, b_off))));
    // The layer that moved along the normal faces outward; the other one is reversed.
    let outer_is_copy = b_off > a_off;
    for f in &p.faces {
        let base: Vec<u32> = f.clone();
        let copy: Vec<u32> = f.iter().map(|i| i + k).collect();
        if outer_is_copy {
            out.faces.push(base.iter().rev().copied().collect());
            out.faces.push(copy);
        } else {
            out.faces.push(base);
            out.faces.push(copy.iter().rev().copied().collect());
        }
    }
    let naked: BTreeSet<Edge> = p.naked_edges().into_iter().collect();
    for f in &p.faces {
        for j in 0..f.len() {
            let (a, b) = (f[j], f[(j + 1) % f.len()]);
            if naked.contains(&edge(a, b)) {
                if outer_is_copy {
                    out.faces.push(vec![a, b, b + k, a + k]);
                } else {
                    out.faces.push(vec![b, a, a + k, b + k]);
                }
            }
        }
    }
    let mut sh = Sharpness::default();
    for (e, &v) in &s.edges {
        sh.edges.insert(*e, v);
        sh.edges.insert(edge(e.0 + k, e.1 + k), v);
    }
    for (&v, &w) in &s.verts {
        sh.verts.insert(v, w);
        sh.verts.insert(v + k, w);
    }
    if crease_edges {
        for e in &naked {
            sh.edges.insert(*e, f64::INFINITY);
            sh.edges.insert(edge(e.0 + k, e.1 + k), f64::INFINITY);
        }
        // Open corners (a border vertex of one face) stay corners on both layers.
        let mut faces_of: HashMap<u32, usize> = HashMap::new();
        for f in &p.faces {
            for &v in f {
                *faces_of.entry(v).or_default() += 1;
            }
        }
        for e in &naked {
            for v in [e.0, e.1] {
                if faces_of.get(&v) == Some(&1) {
                    sh.verts.insert(v, f64::INFINITY);
                    sh.verts.insert(v + k, f64::INFINITY);
                    sh.edges.insert(edge(v, v + k), f64::INFINITY);
                }
            }
        }
    }
    (out, sh)
}

/// Whether a cage thickened from `p` by [`thicken`] has a layer face turned inside out (the
/// thickness is more than the surface's radius of curvature on that side).
pub fn thicken_folds(p: &Poly, q: &Poly) -> bool {
    let k = p.verts.len() as u32;
    let normal = |verts: &[Vec3], f: &[u32], off: u32| -> Vec3 {
        let c = f.iter().fold([0.0; 3], |a, &i| add(a, verts[(i + off) as usize]));
        let c = scale(c, 1.0 / f.len() as f64);
        let mut n = [0.0; 3];
        for j in 0..f.len() {
            let a = sub(verts[(f[j] + off) as usize], c);
            let b = sub(verts[(f[(j + 1) % f.len()] + off) as usize], c);
            n = add(n, cross(a, b));
        }
        n
    };
    p.faces.iter().any(|f| {
        let n0 = normal(&p.verts, f, 0);
        if norm(n0) < 1e-15 {
            return false;
        }
        [0, k].iter().any(|&off| dot(normal(&q.verts, f, off), n0) <= 0.0)
    })
}

/// The open border edges of a cage.
pub fn naked(p: &Poly) -> BTreeSet<Edge> {
    p.naked_edges().into_iter().collect()
}

// ---- Unweld ----------------------------------------------------------------------------------

/// Cut the cage open along `cut`: around every vertex of the cut, faces that are joined only
/// across cut edges get their own copy of the vertex (same place). Returns the new cage and
/// the `(old, copy)` pairs.
pub fn unweld(p: &Poly, cut: &BTreeSet<Edge>) -> (Poly, Vec<(u32, u32)>) {
    let ef = p.edge_faces();
    let mut out = p.clone();
    let mut copies = Vec::new();
    let verts: BTreeSet<u32> = cut.iter().flat_map(|e| [e.0, e.1]).collect();
    for v in verts {
        let fan: Vec<usize> = (0..p.faces.len()).filter(|&f| p.faces[f].contains(&v)).collect();
        // Group the faces round v: joined across an uncut edge at v.
        let mut group: HashMap<usize, usize> = HashMap::new();
        let mut g = 0;
        for &start in &fan {
            if group.contains_key(&start) {
                continue;
            }
            let mut stack = vec![start];
            group.insert(start, g);
            while let Some(f) = stack.pop() {
                let face = &p.faces[f];
                let i = face.iter().position(|&x| x == v).unwrap();
                let n = face.len();
                for w in [face[(i + 1) % n], face[(i + n - 1) % n]] {
                    let e = edge(v, w);
                    if cut.contains(&e) {
                        continue;
                    }
                    for &o in ef.get(&e).into_iter().flatten() {
                        if o != f && !group.contains_key(&o) {
                            group.insert(o, g);
                            stack.push(o);
                        }
                    }
                }
            }
            g += 1;
        }
        for gi in 1..g {
            out.verts.push(p.verts[v as usize]);
            let nv = (out.verts.len() - 1) as u32;
            copies.push((v, nv));
            for (&f, &gg) in &group {
                if gg == gi {
                    for x in out.faces[f].iter_mut() {
                        if *x == v {
                            *x = nv;
                        }
                    }
                }
            }
        }
    }
    (out, copies)
}

// ---- Insert Point ----------------------------------------------------------------------------

/// A new vertex on edge `e` at fraction `t` (from `e.0`). Each quad on the edge becomes a quad
/// and a triangle (the cage stays made of faces of three and four sides, as Lamynus stores them);
/// other faces just take the point.
pub fn insert_point(p: &Poly, e: Edge, t: f64) -> (Poly, u32) {
    let mut out = p.clone();
    let (pa, pb) = (p.verts[e.0 as usize], p.verts[e.1 as usize]);
    out.verts.push(add(pa, scale(sub(pb, pa), t.clamp(0.01, 0.99))));
    let m = (out.verts.len() - 1) as u32;
    let mut extra = Vec::new();
    for (fi, face) in p.faces.iter().enumerate() {
        let n = face.len();
        let Some(k) = (0..n).find(|&k| edge(face[k], face[(k + 1) % n]) == e) else {
            continue;
        };
        let (a, b) = (face[k], face[(k + 1) % n]);
        if n == 4 {
            let (c, d) = (face[(k + 2) % 4], face[(k + 3) % 4]);
            // The triangle goes on the side the point is nearer to.
            let near_a = dist(out.verts[m as usize], p.verts[a as usize])
                < dist(out.verts[m as usize], p.verts[b as usize]);
            if near_a {
                out.faces[fi] = vec![m, b, c, d];
                extra.push(vec![a, m, d]);
            } else {
                out.faces[fi] = vec![a, m, c, d];
                extra.push(vec![m, b, c]);
            }
        } else {
            let mut g = face.clone();
            g.insert(k + 1, m);
            out.faces[fi] = g;
        }
    }
    out.faces.extend(extra);
    (out, m)
}

// ---- Slide -----------------------------------------------------------------------------------

/// Slide the vertices of `chain` (edges) across the faces beside it by `d` (mm; negative goes
/// to the other side), each along its edge leaving the chain, at most 90 % of that edge.
pub fn slide(p: &Poly, chain: &[Edge], d: f64) -> Poly {
    let in_chain: BTreeSet<Edge> = chain.iter().copied().collect();
    let ef = p.edge_faces();
    let verts: BTreeSet<u32> = chain.iter().flat_map(|e| [e.0, e.1]).collect();
    // The side: faces on one side of the chain, grown from the first edge's first face.
    let mut side: BTreeSet<usize> = BTreeSet::new();
    if let Some(first) = chain.first()
        && let Some(f0) = ef.get(first).and_then(|l| l.first())
    {
        let mut stack = vec![*f0];
        side.insert(*f0);
        while let Some(f) = stack.pop() {
            let face = &p.faces[f];
            for k in 0..face.len() {
                let (a, b) = (face[k], face[(k + 1) % face.len()]);
                let e = edge(a, b);
                if in_chain.contains(&e) || !(verts.contains(&a) || verts.contains(&b)) {
                    continue;
                }
                for &o in ef.get(&e).into_iter().flatten() {
                    if o != f && side.insert(o) {
                        stack.push(o);
                    }
                }
            }
        }
    }
    let mut out = p.clone();
    for &v in &verts {
        // Edges leaving the chain at v, on the chosen side (d > 0) or the other.
        let leaving: Vec<u32> = ef
            .iter()
            .filter(|(e, _)| (e.0 == v || e.1 == v) && !in_chain.contains(e))
            .filter(|(_, fs)| fs.iter().any(|f| side.contains(f)) == (d > 0.0))
            .map(|(e, _)| if e.0 == v { e.1 } else { e.0 })
            .collect();
        let Some(&w) = leaving.first() else { continue };
        let (pv, pw) = (p.verts[v as usize], p.verts[w as usize]);
        let l = dist(pv, pw);
        if l > 1e-12 {
            let s = (d.abs() / l).min(0.9);
            out.verts[v as usize] = add(pv, scale(sub(pw, pv), s));
        }
    }
    out
}

// ---- Merge -----------------------------------------------------------------------------------

/// The run of open border edges through `e` between two corners (a border point that one
/// face uses, or where the border meets another border): its points in order, and whether it
/// goes all round (a whole opening without corners).
pub fn border_chain(p: &Poly, e: Edge) -> (Vec<u32>, bool) {
    let nk = naked(p);
    if !nk.contains(&e) {
        return (Vec::new(), false);
    }
    let mut faces_of: HashMap<u32, usize> = HashMap::new();
    for f in &p.faces {
        for &v in f {
            *faces_of.entry(v).or_default() += 1;
        }
    }
    let mut at: HashMap<u32, Vec<Edge>> = HashMap::new();
    for ed in &nk {
        at.entry(ed.0).or_default().push(*ed);
        at.entry(ed.1).or_default().push(*ed);
    }
    let corner = |v: u32| faces_of.get(&v) == Some(&1) || at.get(&v).is_none_or(|l| l.len() != 2);
    // Walk one way from e.1, then the other way from e.0.
    let walk = |from: u32, via: Edge| -> (Vec<u32>, bool) {
        let mut out = vec![from];
        let (mut v, mut came) = (from, via);
        loop {
            if corner(v) {
                return (out, false);
            }
            let Some(next) = at[&v].iter().copied().find(|x| *x != came) else {
                return (out, false);
            };
            let w = if next.0 == v { next.1 } else { next.0 };
            if w == e.0 || w == e.1 {
                return (out, true);
            }
            out.push(w);
            v = w;
            came = next;
        }
    };
    let (fwd, round) = walk(e.1, e);
    if round {
        let mut l = vec![e.0];
        l.extend(fwd);
        return (l, true);
    }
    let (back, _) = walk(e.0, e);
    let mut l: Vec<u32> = back.into_iter().rev().collect();
    l.extend(fwd);
    (l, false)
}

/// Join two runs of open border points with the same number of points: the second run's
/// points move to the middle of their partners and become the same points. Open runs are
/// paired end to end (in the turn that brings them closest), closed ones in any rotation.
pub fn merge_loops(p: &Poly, a: &[u32], b: &[u32], closed: bool) -> Result<Poly, String> {
    if a.len() != b.len() {
        return Err(format!(
            "the two open edges have {} and {} points; they must have the same number",
            a.len(),
            b.len()
        ));
    }
    if a.iter().any(|v| b.contains(v)) {
        return Err("pick two different open edges".into());
    }
    let n = a.len();
    let shifts = if closed { n } else { 1 };
    let mut best = (f64::MAX, 0usize, false);
    for rev in [false, true] {
        for shift in 0..shifts {
            let sum: f64 = (0..n)
                .map(|i| {
                    let j = if rev { (shift + n - i) % n } else { (shift + i) % n };
                    let j = if rev && !closed { n - 1 - i } else { j };
                    dist(p.verts[a[i] as usize], p.verts[b[j] as usize])
                })
                .sum();
            if sum < best.0 {
                best = (sum, shift, rev);
            }
        }
    }
    let mut out = p.clone();
    let mut remap: HashMap<u32, u32> = HashMap::new();
    for i in 0..n {
        let j = if best.2 { (best.1 + n - i) % n } else { (best.1 + i) % n };
        let j = if best.2 && !closed { n - 1 - i } else { j };
        let (va, vb) = (a[i], b[j]);
        out.verts[va as usize] = scale(add(p.verts[va as usize], p.verts[vb as usize]), 0.5);
        remap.insert(vb, va);
    }
    for f in &mut out.faces {
        for v in f.iter_mut() {
            if let Some(&r) = remap.get(v) {
                *v = r;
            }
        }
    }
    Ok(out.compacted())
}

// ---- Flatten Points --------------------------------------------------------------------------

/// The plane closest to `pts` (least squares): its center and unit normal.
pub fn best_plane(pts: &[Vec3]) -> Option<(Vec3, Vec3)> {
    if pts.len() < 3 {
        return None;
    }
    let c = scale(pts.iter().fold([0.0; 3], |a, &v| add(a, v)), 1.0 / pts.len() as f64);
    let mut m = [[0.0f64; 3]; 3];
    for v in pts {
        let d = sub(*v, c);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += d[i] * d[j];
            }
        }
    }
    // Jacobi rotations on the symmetric 3×3 covariance.
    let mut vecs = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut big) = (0, 1, 0.0);
        for i in 0..3 {
            for j in i + 1..3 {
                if m[i][j].abs() > big {
                    big = m[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if big < 1e-15 {
            break;
        }
        let theta = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
        let t = theta.signum().max(0.0).mul_add(2.0, -1.0) / (theta.abs() + (theta * theta + 1.0).sqrt());
        let (cs, sn) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
        let mut r = [[0.0; 3]; 3];
        for (i, row) in r.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        r[p][p] = cs;
        r[q][q] = cs;
        r[p][q] = sn;
        r[q][p] = -sn;
        // m = rᵀ m r, vecs = vecs r
        let mut mr = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                mr[i][j] = (0..3).map(|k| m[i][k] * r[k][j]).sum();
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = (0..3).map(|k| r[k][i] * mr[k][j]).sum();
            }
        }
        let mut nv = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                nv[i][j] = (0..3).map(|k| vecs[i][k] * r[k][j]).sum();
            }
        }
        vecs = nv;
    }
    let k = (0..3).min_by(|&a, &b| m[a][a].total_cmp(&m[b][b])).unwrap();
    let n = unit([vecs[0][k], vecs[1][k], vecs[2][k]]);
    n.iter().all(|x| x.is_finite()).then_some((c, n))
}

/// The vertices `verts` moved onto the plane closest to them.
pub fn flatten(p: &Poly, verts: &BTreeSet<u32>) -> Result<Poly, String> {
    let pts: Vec<Vec3> = verts.iter().map(|&v| p.verts[v as usize]).collect();
    let (c, n) = best_plane(&pts).ok_or("pick at least three points")?;
    let mut out = p.clone();
    for &v in verts {
        let x = p.verts[v as usize];
        out.verts[v as usize] = sub(x, scale(n, dot(sub(x, c), n)));
    }
    Ok(out)
}

// ---- Make Uniform ----------------------------------------------------------------------------

/// Even out the spacing of the cage points: `iterations` rounds, each moving every free point
/// halfway to the middle of its neighbours, along the surface only (the movement along the
/// vertex normal is removed). Points on open borders, creases and in `fixed` stay.
pub fn make_uniform(p: &Poly, s: &Sharpness, fixed: &BTreeSet<u32>, iterations: usize) -> Poly {
    let ef = p.edge_faces();
    let mut nb: Vec<Vec<u32>> = vec![Vec::new(); p.verts.len()];
    let mut locked: BTreeSet<u32> = fixed.clone();
    for (e, fs) in &ef {
        nb[e.0 as usize].push(e.1);
        nb[e.1 as usize].push(e.0);
        if fs.len() != 2 || s.edges.get(e).is_some_and(|k| *k > 0.0) {
            locked.insert(e.0);
            locked.insert(e.1);
        }
    }
    locked.extend(s.verts.keys().copied());
    let mut cur = p.clone();
    for _ in 0..iterations {
        let n = vertex_normals(&cur);
        let mut next = cur.clone();
        for (v, list) in nb.iter().enumerate() {
            if locked.contains(&(v as u32)) || list.is_empty() {
                continue;
            }
            let avg = scale(
                list.iter().fold([0.0; 3], |a, &w| add(a, cur.verts[w as usize])),
                1.0 / list.len() as f64,
            );
            let d = scale(sub(avg, cur.verts[v]), 0.5);
            let d = sub(d, scale(n[v], dot(d, n[v])));
            next.verts[v] = add(cur.verts[v], d);
        }
        cur = next;
    }
    cur
}

/// Blender's Smooth Vertices: each free point moves `factor` of the way to the average of its
/// neighbours, `iterations` times, so bumps and dents even out (the shape shrinks a little, as
/// in Blender). Open borders, creased edges, weighted points and `fixed` stay where they are.
pub fn smooth(p: &Poly, s: &Sharpness, fixed: &BTreeSet<u32>, factor: f64, iterations: usize) -> Poly {
    let ef = p.edge_faces();
    let mut nb: Vec<Vec<u32>> = vec![Vec::new(); p.verts.len()];
    let mut locked: BTreeSet<u32> = fixed.clone();
    for (e, fs) in &ef {
        nb[e.0 as usize].push(e.1);
        nb[e.1 as usize].push(e.0);
        if fs.len() != 2 || s.edges.get(e).is_some_and(|k| *k > 0.0) {
            locked.insert(e.0);
            locked.insert(e.1);
        }
    }
    locked.extend(s.verts.keys().copied());
    let mut cur = p.clone();
    for _ in 0..iterations {
        let mut next = cur.clone();
        for (v, list) in nb.iter().enumerate() {
            if locked.contains(&(v as u32)) || list.is_empty() {
                continue;
            }
            let avg = scale(list.iter().fold([0.0; 3], |a, &w| add(a, cur.verts[w as usize])), 1.0 / list.len() as f64);
            next.verts[v] = add(cur.verts[v], scale(sub(avg, cur.verts[v]), factor));
        }
        cur = next;
    }
    cur
}

// ---- Extrude Along Curve ---------------------------------------------------------------------

/// Rodrigues rotation of `x` taking unit `a` to unit `b` (the shortest turn).
fn turn(a: Vec3, b: Vec3, x: Vec3) -> Vec3 {
    let c = dot(a, b);
    let axis = cross(a, b);
    let s = norm(axis);
    if s < 1e-12 {
        return if c > 0.0 { x } else {
            // Half a turn about any axis normal to a.
            let k = unit(if a[0].abs() < 0.9 { cross(a, [1.0, 0.0, 0.0]) } else { cross(a, [0.0, 1.0, 0.0]) });
            sub(scale(k, 2.0 * dot(k, x)), x)
        };
    }
    let k = scale(axis, 1.0 / s);
    add(
        add(scale(x, c), scale(cross(k, x), s)),
        scale(k, dot(k, x) * (1.0 - c)),
    )
}

/// Extrude the faces `sel` along the curve in `segments` steps: each step is the faces'
/// border moved along the curve (and turned with it); the faces end up at the curve's end.
pub fn extrude_along(
    p: &Poly,
    sel: &BTreeSet<usize>,
    curve: &Path,
    segments: usize,
) -> Result<(Poly, BTreeSet<usize>, Vec<(u32, u32)>), String> {
    if sel.is_empty() {
        return Err("select the faces to extrude".into());
    }
    let segments = segments.max(1);
    let len = curve.length();
    if len < 1e-9 {
        return Err("the curve is too short".into());
    }
    let mut region: BTreeMap<Edge, usize> = BTreeMap::new();
    for &f in sel {
        let face = &p.faces[f];
        for k in 0..face.len() {
            *region.entry(edge(face[k], face[(k + 1) % face.len()])).or_default() += 1;
        }
    }
    let verts = p.face_verts(sel);
    let o = curve.at(0.0);
    // Parallel-transported tangents along the curve.
    let mut tangents = vec![unit(curve.tangent(0.0))];
    for i in 1..=segments {
        tangents.push(unit(curve.tangent(len * i as f64 / segments as f64)));
    }
    let mut out = p.clone();
    let mut copies = Vec::new();
    let mut prev: HashMap<u32, u32> = verts.iter().map(|&v| (v, v)).collect();
    let mut walls = Vec::new();
    for i in 1..=segments {
        let at = curve.at(len * i as f64 / segments as f64);
        let mut cur: HashMap<u32, u32> = HashMap::new();
        for &v in &verts {
            let x = sub(p.verts[v as usize], o);
            out.verts.push(add(at, turn(tangents[0], tangents[i], x)));
            let id = (out.verts.len() - 1) as u32;
            cur.insert(v, id);
            copies.push((v, id));
        }
        for &f in sel {
            let face = &p.faces[f];
            for k in 0..face.len() {
                let (a, b) = (face[k], face[(k + 1) % face.len()]);
                if region[&edge(a, b)] == 1 {
                    walls.push(vec![prev[&a], prev[&b], cur[&b], cur[&a]]);
                }
            }
        }
        prev = cur;
    }
    for &f in sel {
        out.faces[f] = p.faces[f].iter().map(|v| prev[v]).collect();
    }
    out.faces.extend(walls);
    Ok((out, sel.clone(), copies))
}

#[cfg(test)]
mod tests {
    use super::super::{box_cage, grid, sharp};
    use super::*;

    fn plate() -> Poly {
        // A 4 × 4 mm square plate of 4 × 4 faces in the XY plane, normals +Z.
        let rows: Vec<Vec<Vec3>> = (0..5)
            .map(|i| (0..5).map(|j| [i as f64, j as f64, 0.0]).collect())
            .collect();
        let p = grid(&rows, false, false).oriented();
        if p.face_normal(0)[2] < 0.0 { p.flipped() } else { p }
    }

    #[test]
    fn thicken_rim_is_round_without_crease_and_square_with_it() {
        let p = plate();
        assert!(p.face_normal(0)[2] > 0.0);
        for crease in [false, true] {
            let (q, s) = thicken(&p, &Sharpness::default(), 1.0, Direction::Normal, crease);
            assert_eq!(q.verts.len(), 50);
            let m = q.oriented();
            assert!(m.to_mesh().is_closed(), "thickened plate is closed");
            let fine = sharp::subdivide(&q, 4, &s);
            // Points on the top layer (z ≈ 1) — how far out do they reach in x?
            let top_x = fine
                .verts
                .iter()
                .filter(|v| (v[2] - 1.0).abs() < 1e-6 && (v[1] - 2.0).abs() < 0.3)
                .map(|v| v[0])
                .fold(f64::MIN, f64::max);
            let side_x = fine
                .verts
                .iter()
                .filter(|v| (v[1] - 2.0).abs() < 0.3)
                .map(|v| v[0])
                .fold(f64::MIN, f64::max);
            if crease {
                // Square: the top stays flat right to the side wall at x = 4.
                assert!((top_x - 4.0).abs() < 1e-6, "top reaches {top_x}");
                assert!((side_x - 4.0).abs() < 1e-6, "{side_x}");
            } else {
                // Round: the flat top stops well inside the border and the side bulges.
                assert!(top_x < 3.6, "top reaches {top_x}");
                assert!(side_x < 4.0 && side_x > 3.4, "{side_x}");
            }
        }
    }

    #[test]
    fn thicken_smooth_result_is_close_to_the_thickness_on_a_ring() {
        // An open tube Ø17 × 6 mm of 12 × 3 faces (a coarse ring band), thickened 1.6 mm.
        let rows: Vec<Vec<Vec3>> = (0..12)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / 12.0;
                (0..4).map(|j| [8.5 * a.cos(), 8.5 * a.sin(), -3.0 + 2.0 * j as f64]).collect()
            })
            .collect();
        let band = grid(&rows, true, false).oriented();
        let band = if band.face_normal(0)[0] * band.face_center(0)[0] + band.face_normal(0)[1] * band.face_center(0)[1] < 0.0 {
            band.flipped()
        } else {
            band
        };
        for crease in [false, true] {
            let (q, sh) = thicken(&band, &Sharpness::default(), 1.6, Direction::Normal, crease);
            let fine = sharp::subdivide(&q, 3, &sh);
            let mid: Vec<f64> = fine
                .verts
                .iter()
                .filter(|v| v[2].abs() < 0.05)
                .map(|v| v[0].hypot(v[1]))
                .collect();
            let (lo, hi) = mid.iter().fold((f64::MAX, f64::MIN), |(a, b), &r| (a.min(r), b.max(r)));
            let wall = hi - lo;
            assert!((wall - 1.6).abs() < 0.04, "crease {crease}: wall {wall} ({lo}..{hi})");
        }
    }

    #[test]
    fn thicken_keeps_earlier_creases_on_both_layers() {
        let p = plate();
        let s = Sharpness::hard([edge(0, 1)]);
        let (_, t) = thicken(&p, &s, 0.5, Direction::Both, false);
        assert_eq!(t.edges.len(), 2);
        assert!(t.edges.contains_key(&edge(25, 26)));
    }

    #[test]
    fn semi_sharp_is_between_smooth_and_hard() {
        let p = box_cage([-1.0; 3], [1.0; 3], [1, 1, 1]);
        let corner = p
            .verts
            .iter()
            .position(|v| v.iter().all(|x| (*x - 1.0).abs() < 1e-9))
            .unwrap() as u32;
        let reach = |s: &Sharpness| {
            sharp::subdivide(&p, 4, s)
                .verts
                .iter()
                .map(|v| v[0] + v[1] + v[2])
                .fold(f64::MIN, f64::max)
        };
        let smooth = reach(&Sharpness::default());
        let mut s = Sharpness::default();
        s.verts.insert(corner, 1.0);
        let half = reach(&s);
        s.verts.insert(corner, f64::INFINITY);
        let hard = reach(&s);
        assert!((hard - 3.0).abs() < 1e-9, "{hard}");
        assert!(smooth < half && half < hard, "{smooth} {half} {hard}");
    }

    // The Catmull–Clark step as it was before semi-sharp creases (kept here to prove the
    // hard-crease wrapper gives the same points, except at darts, which now follow the
    // smooth rule).
    fn old_catmull_clark(p: &Poly, creases: &BTreeSet<Edge>) -> super::super::Poly {
        let nv = p.verts.len();
        let ef = p.edge_faces();
        let fp: Vec<Vec3> = (0..p.faces.len()).map(|f| p.face_center(f)).collect();
        let edges: Vec<Edge> = ef.keys().copied().collect();
        let eidx: HashMap<Edge, usize> = edges.iter().enumerate().map(|(i, e)| (*e, i)).collect();
        let sharp = |e: &Edge| ef[e].len() != 2 || creases.contains(e);
        let ep: Vec<Vec3> = edges
            .iter()
            .map(|e| {
                let (a, b) = (p.verts[e.0 as usize], p.verts[e.1 as usize]);
                if sharp(e) {
                    scale(add(a, b), 0.5)
                } else {
                    let f = &ef[e];
                    scale(add(add(a, b), add(fp[f[0]], fp[f[1]])), 0.25)
                }
            })
            .collect();
        // Per vertex: incident faces and edges.
        let mut vf: Vec<Vec<usize>> = vec![Vec::new(); nv];
        for (i, f) in p.faces.iter().enumerate() {
            for &v in f {
                vf[v as usize].push(i);
            }
        }
        let mut ve: Vec<Vec<Edge>> = vec![Vec::new(); nv];
        for e in &edges {
            ve[e.0 as usize].push(*e);
            ve[e.1 as usize].push(*e);
        }
        let vp: Vec<Vec3> = (0..nv)
            .map(|v| {
                let pv = p.verts[v];
                let es = &ve[v];
                if es.is_empty() {
                    return pv;
                }
                let sharp_es: Vec<&Edge> = es.iter().filter(|e| sharp(e)).collect();
                match sharp_es.len() {
                    0 => {
                        let n = es.len() as f64;
                        let f = scale(
                            vf[v].iter().fold([0.0; 3], |a, &i| add(a, fp[i])),
                            1.0 / vf[v].len() as f64,
                        );
                        let r = scale(
                            es.iter().fold([0.0; 3], |a, e| {
                                add(
                                    a,
                                    scale(add(p.verts[e.0 as usize], p.verts[e.1 as usize]), 0.5),
                                )
                            }),
                            1.0 / n,
                        );
                        scale(add(add(f, scale(r, 2.0)), scale(pv, n - 3.0)), 1.0 / n)
                    }
                    1 => pv,
                    // A corner of an open border (one face) stays put.
                    2 if vf[v].len() == 1 => pv,
                    2 => {
                        let other =
                            |e: &Edge| p.verts[if e.0 as usize == v { e.1 } else { e.0 } as usize];
                        add(
                            scale(pv, 0.75),
                            scale(add(other(sharp_es[0]), other(sharp_es[1])), 0.125),
                        )
                    }
                    _ => pv,
                }
            })
            .collect();
        let mut verts = vp;
        let e_base = verts.len() as u32;
        verts.extend(ep.iter().copied());
        let f_base = verts.len() as u32;
        verts.extend(fp.iter().copied());
        let mut faces = Vec::new();
        for (i, f) in p.faces.iter().enumerate() {
            let n = f.len();
            for k in 0..n {
                let (prev, cur, next) = (f[(k + n - 1) % n], f[k], f[(k + 1) % n]);
                faces.push(vec![
                    cur,
                    e_base + eidx[&edge(cur, next)] as u32,
                    f_base + i as u32,
                    e_base + eidx[&edge(prev, cur)] as u32,
                ]);
            }
        }
        super::super::Poly { verts, faces }
    }

    #[test]
    fn hard_wrapper_matches_the_old_step_without_darts() {
        use lamynus_addon_abi::session::sub as vsub;
        let cube = box_cage([-1.0; 3], [2.0, 1.0, 1.5], [3, 2, 2]);
        let p = plate();
        // Creases: a closed loop round the cube's middle, and none.
        let ef = cube.edge_faces();
        let ring: BTreeSet<Edge> = ef
            .keys()
            .copied()
            .filter(|e| (cube.verts[e.0 as usize][2] - 0.25).abs() < 1e-9 && (cube.verts[e.1 as usize][2] - 0.25).abs() < 1e-9)
            .collect();
        assert!(ring.len() >= 8);
        for (cage, cr) in [(&cube, BTreeSet::new()), (&cube, ring.clone()), (&p, BTreeSet::new())] {
            let a = super::super::catmull_clark(cage, &cr);
            let b = old_catmull_clark(cage, &cr);
            assert_eq!(a.faces, b.faces);
            for (x, y) in a.verts.iter().zip(&b.verts) {
                assert!(norm(vsub(*x, *y)) < 1e-12, "{x:?} {y:?}");
            }
        }
    }

    #[test]
    fn carry_follows_split_edges_moves_and_copies() {
        let p = plate();
        let s = Sharpness::hard([edge(0, 1)]);
        let (q, _) = insert_point(&p, edge(0, 1), 0.5);
        let c = carry(&p, &s, &q, &Carry::Index(vec![]));
        assert_eq!(c.edges.len(), 2, "{:?}", c.edges);
        let (u, copies) = unweld(&p, &BTreeSet::from([edge(6, 7), edge(7, 8)]));
        assert!(!copies.is_empty());
        let _ = carry(&p, &s, &u, &Carry::Index(copies));
        let mut moved = p.clone();
        moved.verts[0][2] += 3.0;
        let c = carry(&p, &s, &moved, &Carry::Index(vec![]));
        assert_eq!(c.edges.len(), 1);
    }

    #[test]
    fn unweld_opens_the_cage_along_the_cut() {
        let p = plate();
        // A cut right across the plate along x = 2 (vertices 10..14).
        let cut: BTreeSet<Edge> = (10..14).map(|v| edge(v, v + 1)).collect();
        let before = p.naked_edges().len();
        let (q, copies) = unweld(&p, &cut);
        assert_eq!(copies.len(), 5);
        assert_eq!(q.naked_edges().len(), before + 8);
    }

    #[test]
    fn slide_flatten_uniform_merge_extrude() {
        let p = plate();
        let chain: Vec<Edge> = (10..14).map(|v| edge(v, v + 1)).collect();
        let q = slide(&p, &chain, 0.25);
        let xs: BTreeSet<i64> = (10..15).map(|v| (q.verts[v][0] * 100.0).round() as i64).collect();
        assert_eq!(xs.len(), 1, "the loop moves as one");
        assert!(xs.iter().all(|x| (*x - 200).abs() == 25));

        let mut bumpy = p.clone();
        bumpy.verts[12][2] = 0.4;
        let all: BTreeSet<u32> = (0..25).collect();
        let f = flatten(&bumpy, &all).unwrap();
        let (c, n) = best_plane(&f.verts).unwrap();
        assert!(f.verts.iter().all(|v| dot(sub(*v, c), n).abs() < 1e-9));

        let mut uneven = p.clone();
        uneven.verts[12] = [2.6, 2.6, 0.0];
        let u = make_uniform(&uneven, &Sharpness::default(), &BTreeSet::new(), 20);
        assert!(dist(u.verts[12], [2.0, 2.0, 0.0]) < 0.05, "{:?}", u.verts[12]);
        assert!(u.verts[0] == p.verts[0], "border stays");

        // Two plates side by side merge along their facing borders.
        let mut two = p.clone();
        let base = two.verts.len() as u32;
        two.verts.extend(p.verts.iter().map(|v| [v[0] + 4.1, v[1], v[2]]));
        two.faces.extend(p.faces.iter().map(|f| f.iter().map(|i| i + base).collect::<Vec<_>>()));
        let a: Vec<u32> = (20..25).collect();
        let b: Vec<u32> = (base..base + 5).collect();
        let m = merge_loops(&two, &a, &b, false).unwrap();
        let (chain, round) = border_chain(&two, edge(20, 21));
        assert_eq!((chain.len(), round), (5, false), "{chain:?}");
        assert_eq!(m.verts.len(), 45);
        assert_eq!(m.naked_edges().len(), 16 + 8);

        let path = Path::new(&[[2.0, 2.0, 0.0], [2.0, 2.0, 3.0], [2.0, 5.0, 6.0]], false).unwrap();
        let sel = BTreeSet::from([5usize]);
        let (e, _, copies) = extrude_along(&p, &sel, &path, 4).unwrap();
        assert_eq!(copies.len(), 16);
        assert_eq!(e.faces.len(), 16 + 16);
        let top = e.face_center(5);
        assert!(dist(top, path.at(path.length())) < 1.5, "{top:?}");
    }
}
