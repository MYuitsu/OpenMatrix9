use super::*;
use crate::mesh_repair::reduction::{self, Options, triangle_count};

struct Branch {
    lo: Point3,
    hi: Point3,
    range: std::ops::Range<usize>,
    children: Option<[usize; 2]>,
}
fn build(mesh: &Mesh, tris: &mut [([u32; 3], u32)], base: usize, nodes: &mut Vec<Branch>) -> usize {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for (ids, _) in tris.iter() {
        for id in ids {
            let p = mesh.vertices[*id as usize];
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k])
            }
        }
    }
    let index = nodes.len();
    nodes.push(Branch {
        lo,
        hi,
        range: base..base + tris.len(),
        children: None,
    });
    if tris.len() > 16 {
        let axis = (0..3)
            .max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
            .unwrap();
        let mid = tris.len() / 2;
        let score = |ids: [u32; 3]| {
            ids.iter()
                .map(|&i| mesh.vertices[i as usize][axis])
                .sum::<f64>()
        };
        tris.select_nth_unstable_by(mid, |a, b| {
            score(a.0).total_cmp(&score(b.0)).then(a.1.cmp(&b.1))
        });
        let (l, r) = tris.split_at_mut(mid);
        let a = build(mesh, l, base, nodes);
        let b = build(mesh, r, base + mid, nodes);
        nodes[index].children = Some([a, b]);
    }
    index
}
fn box_distance(p: Point3, b: &Branch) -> f64 {
    (0..3)
        .map(|k| (p[k] - p[k].clamp(b.lo[k], b.hi[k])).powi(2))
        .sum()
}
fn closest(p: Point3, v: [Point3; 3]) -> ([f64; 3], f64) {
    let a = sub(v[1], v[0]);
    let b = sub(v[2], v[0]);
    let d = sub(p, v[0]);
    let (aa, ab, bb) = (dot(a, a), dot(a, b), dot(b, b));
    let det = aa * bb - ab * ab;
    if det > 0. {
        let y = (dot(d, a) * bb - dot(d, b) * ab) / det;
        let z = (dot(d, b) * aa - dot(d, a) * ab) / det;
        if y >= 0. && z >= 0. && y + z <= 1. {
            let delta = sub(d, add(mul(a, y), mul(b, z)));
            return ([1. - y - z, y, z], dot(delta, delta));
        }
    }
    let mut best = ([1., 0., 0.], f64::INFINITY);
    for i in 0..3 {
        let j = (i + 1) % 3;
        let e = sub(v[j], v[i]);
        let t = (dot(sub(p, v[i]), e) / dot(e, e).max(f64::MIN_POSITIVE)).clamp(0., 1.);
        let q = sub(p, add(v[i], mul(e, t)));
        let dist = dot(q, q);
        if dist < best.1 {
            let mut w = [0.; 3];
            w[i] = 1. - t;
            w[j] = t;
            best = (w, dist)
        }
    }
    best
}
fn components(mesh: &Mesh) -> Vec<usize> {
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i]
        }
        i
    }
    let mut parents = (0..mesh.vertices.len()).collect::<Vec<_>>();
    for f in &mesh.faces {
        let a = root(&mut parents, f[0] as usize);
        for &v in &f[1..] {
            let b = root(&mut parents, v as usize);
            parents[b] = a;
        }
    }
    (0..parents.len()).map(|i| root(&mut parents, i)).collect()
}
pub fn coarse_level(
    fine: &Mesh,
    target: usize,
    limits: &Limits,
    cancel: &Cancellation,
) -> Result<Level> {
    if target == 0 || target >= triangle_count(fine) {
        return Err(Error::Invalid("coarse triangle target"));
    }
    let (coarse, _) = reduction::reduce(
        fine,
        None,
        Options {
            triangles: target,
            feature_angle: 45.,
            accuracy: 8,
        },
        limits,
        cancel,
    )?;
    if triangle_count(&coarse) >= triangle_count(fine) {
        return Err(Error::Invalid("no safe edge collapses"));
    }
    let fine_groups = components(fine);
    let coarse_groups = components(&coarse);
    let key = |p: Point3| p.map(|x| if x == 0. { 0 } else { x.to_bits() });
    let mut full = HashMap::new();
    for (&p, &id) in fine.vertices.iter().zip(&fine_groups) {
        full.entry(key(p))
            .and_modify(|v| {
                if *v != id {
                    *v = usize::MAX
                }
            })
            .or_insert(id);
    }
    let mut groups = HashMap::new();
    for (&p, &id) in coarse.vertices.iter().zip(&coarse_groups) {
        if let Some(&g) = full.get(&key(p)) {
            if g != usize::MAX {
                if groups.insert(id, g).is_some_and(|old| old != g) {
                    return Err(Error::Invalid("ambiguous coarse surface component"));
                }
            }
        }
    }
    let mut norms = vec![[0.; 3]; fine.vertices.len()];
    for (ids, _) in triangles(fine)? {
        let [a, b, c] = ids.map(|i| fine.vertices[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        for id in ids {
            norms[id as usize] = add(norms[id as usize], n)
        }
    }
    let mut tris = triangles(&coarse)?;
    let mut nodes = Vec::new();
    build(&coarse, &mut tris, 0, &mut nodes);
    let mut bindings = Vec::with_capacity(fine.vertices.len());
    for (i, &p) in fine.vertices.iter().enumerate() {
        if i % 256 == 0 && cancel.is_canceled() {
            return Err(Error::Canceled);
        }
        let mut best = None;
        let mut dist = f64::INFINITY;
        let mut stack = vec![0usize];
        while let Some(j) = stack.pop() {
            let n = &nodes[j];
            if box_distance(p, n) > dist {
                continue;
            }
            if let Some([a, b]) = n.children {
                if box_distance(p, &nodes[a]) < box_distance(p, &nodes[b]) {
                    stack.extend([b, a])
                } else {
                    stack.extend([a, b])
                }
                continue;
            }
            for &(ids, face) in &tris[n.range.clone()] {
                if groups.get(&coarse_groups[ids[0] as usize]) != Some(&fine_groups[i]) {
                    continue;
                }
                let v = ids.map(|k| coarse.vertices[k as usize]);
                let normal = cross(sub(v[1], v[0]), sub(v[2], v[0]));
                if dot(normal, norms[i]) <= 0. {
                    continue;
                }
                let (weights, d) = closest(p, v);
                if d < dist {
                    best = Some(Binding { ids, weights, face });
                    dist = d;
                }
            }
        }
        bindings.push(best.ok_or(Error::Invalid("coarse surface has no same-side parent"))?);
    }
    Ok(Level {
        mesh: coarse,
        rounded: false,
        imported: bindings,
    })
}
