// SPDX-License-Identifier: LGPL-2.1-or-later
//! Catmull–Clark subdivision with semi-sharp creases (DeRose, Kass and Truong, "Subdivision
//! Surfaces in Character Animation", SIGGRAPH 1998).
//!
//! Every edge and every vertex may carry a sharpness `s`:
//! - `0`: smooth (the plain Catmull–Clark rules);
//! - `s ≥ 1`: sharp for this step (edge midpoint, crease or corner vertex rule), and `s − 1`
//!   on the new edges / the same vertex for the next step;
//! - `0 < s < 1`: the smooth and the sharp result blended by `s`;
//! - `f64::INFINITY`: sharp at every level (a hard crease or corner).
//!
//! Open border edges are always infinitely sharp. A vertex with one sharp edge is a dart and
//! takes the smooth rule; with two it takes the crease rule; with more, or with its own
//! sharpness, the corner rule (it keeps its place). An open corner (one face, two border
//! edges) keeps its place too.
use super::{Edge, Poly, edge};
use lamynus_addon_abi::session::{Vec3, add, scale};
use std::collections::{BTreeMap, HashMap};

/// Edge sharpness by edge, vertex sharpness by vertex index.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sharpness {
    pub edges: BTreeMap<Edge, f64>,
    pub verts: BTreeMap<u32, f64>,
}

impl Sharpness {
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.verts.is_empty()
    }
    /// Hard creases on `edges`.
    pub fn hard(edges: impl IntoIterator<Item = Edge>) -> Sharpness {
        Sharpness {
            edges: edges.into_iter().map(|e| (e, f64::INFINITY)).collect(),
            verts: BTreeMap::new(),
        }
    }
    fn edge(&self, e: &Edge) -> f64 {
        self.edges.get(e).copied().unwrap_or(0.0)
    }
}

fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    add(scale(a, 1.0 - t), scale(b, t))
}

/// The sharpness one step later.
fn next(s: f64) -> f64 {
    if s.is_infinite() { s } else { (s - 1.0).max(0.0) }
}

/// One Catmull–Clark step with sharpness; returns the new cage and the sharpness on it.
/// Vertex `v` of `p` stays vertex `v`; edge `i` (in [`Poly::edge_faces`] order) gets the
/// point `p.verts.len() + i`; face `f` the point after all edge points.
pub fn step(p: &Poly, s: &Sharpness) -> (Poly, Sharpness) {
    let nv = p.verts.len();
    let ef = p.edge_faces();
    let fp: Vec<Vec3> = (0..p.faces.len()).map(|f| p.face_center(f)).collect();
    let edges: Vec<Edge> = ef.keys().copied().collect();
    let eidx: HashMap<Edge, usize> = edges.iter().enumerate().map(|(i, e)| (*e, i)).collect();
    let sharp = |e: &Edge| -> f64 {
        if ef[e].len() != 2 { f64::INFINITY } else { s.edge(e) }
    };
    let ep: Vec<Vec3> = edges
        .iter()
        .map(|e| {
            let (a, b) = (p.verts[e.0 as usize], p.verts[e.1 as usize]);
            let mid = scale(add(a, b), 0.5);
            let k = sharp(e);
            if k >= 1.0 {
                return mid;
            }
            let f = &ef[e];
            let smooth = scale(add(add(a, b), add(fp[f[0]], fp[f[1]])), 0.25);
            if k > 0.0 { lerp(smooth, mid, k) } else { smooth }
        })
        .collect();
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
            if es.is_empty() || vf[v].is_empty() {
                return pv;
            }
            let n = es.len() as f64;
            let smooth = {
                let f = scale(
                    vf[v].iter().fold([0.0; 3], |a, &i| add(a, fp[i])),
                    1.0 / vf[v].len() as f64,
                );
                let r = scale(
                    es.iter().fold([0.0; 3], |a, e| {
                        add(a, scale(add(p.verts[e.0 as usize], p.verts[e.1 as usize]), 0.5))
                    }),
                    1.0 / n,
                );
                scale(add(add(f, scale(r, 2.0)), scale(pv, n - 3.0)), 1.0 / n)
            };
            let sharp_es: Vec<(Edge, f64)> = es
                .iter()
                .map(|e| (*e, sharp(e)))
                .filter(|(_, k)| *k > 0.0)
                .collect();
            let own = s.verts.get(&(v as u32)).copied().unwrap_or(0.0);
            // The sharp rule and how strongly it applies.
            let (target, k) = if own > 0.0 || sharp_es.len() >= 3 {
                let avg = if sharp_es.len() >= 3 {
                    sharp_es.iter().map(|x| x.1).sum::<f64>() / sharp_es.len() as f64
                } else {
                    0.0
                };
                (pv, own.max(avg))
            } else if sharp_es.len() == 2 {
                if vf[v].len() == 1 && sharp_es.iter().all(|x| x.1.is_infinite()) {
                    // An open corner keeps its place.
                    (pv, f64::INFINITY)
                } else {
                    let other = |e: &Edge| p.verts[if e.0 as usize == v { e.1 } else { e.0 } as usize];
                    let crease = add(
                        scale(pv, 0.75),
                        scale(add(other(&sharp_es[0].0), other(&sharp_es[1].0)), 0.125),
                    );
                    (crease, (sharp_es[0].1 + sharp_es[1].1) / 2.0)
                }
            } else {
                return smooth;
            };
            if k >= 1.0 { target } else { lerp(smooth, target, k) }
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
    let mut out = Sharpness::default();
    for (e, &k) in &s.edges {
        let Some(&i) = eidx.get(e) else { continue };
        let k = next(k);
        if k > 0.0 {
            let m = e_base + i as u32;
            out.edges.insert(edge(e.0, m), k);
            out.edges.insert(edge(m, e.1), k);
        }
    }
    for (&v, &k) in &s.verts {
        let k = next(k);
        if k > 0.0 && (v as usize) < nv {
            out.verts.insert(v, k);
        }
    }
    (Poly { verts, faces }, out)
}

/// `levels` steps.
pub fn subdivide(p: &Poly, levels: usize, s: &Sharpness) -> Poly {
    let (mut cur, mut sh) = (p.clone(), s.clone());
    for _ in 0..levels {
        let (q, t) = step(&cur, &sh);
        cur = q;
        sh = t;
    }
    cur
}

/// `levels` steps, with the sharpness left on the finer cage (hard creases stay creased).
pub fn refine(p: &Poly, levels: usize, s: &Sharpness) -> (Poly, Sharpness) {
    let (mut cur, mut sh) = (p.clone(), s.clone());
    for _ in 0..levels {
        let (q, t) = step(&cur, &sh);
        cur = q;
        sh = t;
    }
    (cur, sh)
}

/// Sharpness as stored with the object: `{"edges": [[a, b, s]], "verts": [[v, s]]}`, `"inf"`
/// for a hard crease or corner.
pub fn sharp_json(s: &Sharpness) -> serde_json::Value {
    let k = |x: f64| if x.is_finite() { serde_json::json!(x) } else { serde_json::json!("inf") };
    serde_json::json!({
        "edges": s.edges.iter().map(|(e, x)| serde_json::json!([e.0, e.1, k(*x)])).collect::<Vec<_>>(),
        "verts": s.verts.iter().map(|(v, x)| serde_json::json!([v, k(*x)])).collect::<Vec<_>>(),
    })
}

/// [`sharp_json`] read back (entries that do not fit `p` are dropped).
pub fn sharp_from_json(v: &serde_json::Value, p: &Poly) -> Sharpness {
    let k = |x: &serde_json::Value| match x {
        serde_json::Value::String(s) if s == "inf" => Some(f64::INFINITY),
        x => x.as_f64().filter(|x| x.is_finite() && *x > 0.0),
    };
    let n = p.verts.len() as u64;
    let edges_of = p.edge_faces();
    let mut s = Sharpness::default();
    for e in v.get("edges").and_then(|e| e.as_array()).into_iter().flatten() {
        if let (Some(a), Some(b), Some(x)) = (e.get(0).and_then(|a| a.as_u64()), e.get(1).and_then(|b| b.as_u64()), e.get(2).and_then(k))
            && a < n && b < n && edges_of.contains_key(&edge(a as u32, b as u32))
        {
            s.edges.insert(edge(a as u32, b as u32), x);
        }
    }
    for e in v.get("verts").and_then(|e| e.as_array()).into_iter().flatten() {
        if let (Some(a), Some(x)) = (e.get(0).and_then(|a| a.as_u64()), e.get(1).and_then(k))
            && a < n
        {
            s.verts.insert(a as u32, x);
        }
    }
    s
}
