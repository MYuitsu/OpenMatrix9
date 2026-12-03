use super::*;
use std::collections::{BTreeMap, BTreeSet};
type Edge = (u32, u32);

/// A centre fan gives both halves of a symmetric quad the same diagonal pattern.
pub fn dynamic_triangles(src: &Mesh) -> Result<Mesh> {
    let mut out = src.clone();
    out.faces.clear();
    out.corner_uvs.clear();
    let mut off = 0;
    for f in &src.faces {
        if f.len() == 3 {
            out.faces.push(f.clone());
            if !src.corner_uvs.is_empty() {
                out.corner_uvs
                    .extend_from_slice(&src.corner_uvs[off..off + 3])
            }
        } else {
            let id = out.vertices.len() as u32;
            out.vertices
                .push(center(f.iter().map(|&v| src.vertices[v as usize]), 4));
            if !src.colors.is_empty() {
                out.colors.push(
                    center(f.iter().map(|&v| src.colors[v as usize].map(f64::from)), 4)
                        .map(|v| v.round() as u8),
                )
            }
            if !src.normals.is_empty() {
                out.normals.push([0.; 3]);
            }
            for k in 0..4 {
                out.faces.push(vec![f[k], f[(k + 1) % 4], id]);
                if !src.corner_uvs.is_empty() {
                    let uv = &src.corner_uvs[off..off + 4];
                    out.corner_uvs
                        .extend([uv[k], uv[(k + 1) % 4], center(uv.iter().copied(), 4)]);
                }
            }
        }
        off += f.len();
    }
    refresh_normals(&mut out);
    Ok(out)
}

/// Retessellate the selected connected patch. Incident faces on the edge of
/// the patch receive matching splits to avoid T-junctions.
pub fn remesh_patch(
    src: &Mesh,
    world: &[Point3],
    patch: &BTreeSet<Edge>,
    target: f64,
    limits: &Limits,
) -> Result<Option<Mesh>> {
    remesh_mirrored_patch(src, world, patch, target, limits, [false; 3])
}

pub fn remesh_mirrored_patch(
    src: &Mesh,
    world: &[Point3],
    patch: &BTreeSet<Edge>,
    target: f64,
    limits: &Limits,
    axes: [bool; 3],
) -> Result<Option<Mesh>> {
    let (mesh, changed) = remesh_owned_patch(src.clone(), world, patch, target, limits, axes)?;
    Ok(changed.then_some(mesh))
}

/// The stroke worker owns this mesh. Carry untouched face buffers through to the next dab.
pub fn remesh_owned_patch(
    mut src: Mesh,
    world: &[Point3],
    patch: &BTreeSet<Edge>,
    target: f64,
    limits: &Limits,
    axes: [bool; 3],
) -> Result<(Mesh, bool)> {
    if !target.is_finite() || target <= 0. || world.len() != src.vertices.len() {
        return Err(Error::Invalid("dynamic edge length"));
    }
    let mut long = BTreeSet::new();
    let mut short = Vec::new();
    for &(a, b) in patch {
        if a >= b || b as usize >= world.len() {
            return Err(Error::Invalid("dynamic patch edge"));
        }
        let d = sub(world[a as usize], world[b as usize]);
        let len = dot(d, d);
        if len > (target * 1.45).powi(2) {
            long.insert((a, b));
        } else if len < (target * 0.65).powi(2) {
            short.push((len, a, b));
        }
    }
    if long.is_empty() && short.is_empty() {
        return Ok((src, false));
    }
    let mut candidates = vec![false; world.len()];
    for &(a, b) in &long {
        candidates[a as usize] = true;
        candidates[b as usize] = true;
    }
    for &(_, a, b) in &short {
        candidates[a as usize] = true;
        candidates[b as usize] = true;
    }
    let mut neighbors = HashMap::<u32, BTreeSet<u32>>::new();
    let mut incident = BTreeMap::<Edge, (usize, usize)>::new();
    let mut vertex_faces = vec![Vec::new(); world.len()];
    let mut protected = BTreeSet::new();
    let mut uvs = HashMap::new();
    let mut face_normals = vec![[0.; 3]; src.faces.len()];
    for (fi, f) in src.faces.iter().enumerate() {
        if f.len() != 3 {
            return Err(Error::Invalid("Dyntopo needs triangles"));
        }
        if !f.iter().any(|&v| candidates[v as usize]) {
            continue;
        }
        for &v in f {
            vertex_faces[v as usize].push(fi);
        }
        let [a, b, c] = [f[0], f[1], f[2]].map(|v| world[v as usize]);
        let norm = normalized(cross(sub(b, a), sub(c, a))).unwrap_or([0.; 3]);
        face_normals[fi] = norm;
        for k in 0..3 {
            let (a, b) = (f[k], f[(k + 1) % 3]);
            let key = edge(a, b);
            neighbors.entry(a).or_default().insert(b);
            neighbors.entry(b).or_default().insert(a);
            let e = incident.entry(key).or_insert((fi, 0));
            e.1 += 1;
            if dot(face_normals[e.0], norm) < 0.7071067811865476 {
                protected.extend([a, b]);
            }
            if !src.corner_uvs.is_empty() {
                let uv = src.corner_uvs[fi * 3 + k];
                if uvs.insert(a, uv).is_some_and(|old| old != uv) {
                    protected.insert(a);
                }
            }
        }
    }
    for (&(a, b), &(_, n)) in &incident {
        if n != 2 {
            protected.extend([a, b]);
        }
    }
    // Opposite patches choose the same independent edges even when the two
    // sides have different vertex numbering or tiny floating-point differences.
    let extent = src
        .vertices
        .iter()
        .flatten()
        .fold(1.0_f64, |a, &b| a.max(b.abs()));
    let key = |v: u32| {
        let p = src.vertices[v as usize];
        std::array::from_fn::<_, 3, _>(|i| {
            let x = if axes[i] { p[i].abs() } else { p[i] };
            (x * (1e9 / extent)).round() as i64
        })
    };
    short.sort_by_cached_key(|&(len, a, b)| {
        let a = key(a);
        let b = key(b);
        (
            (len / (target * target) * 1e9).round() as i64,
            a.min(b),
            a.max(b),
        )
    });
    let mut busy = BTreeSet::new();
    let mut merge = HashMap::new();
    let mut mids = HashMap::new();
    let mut out = Mesh {
        vertices: src.vertices.clone(),
        normals: src.normals.clone(),
        colors: src.colors.clone(),
        faces: Vec::with_capacity(src.faces.len() + long.len() * 2),
        corner_uvs: Vec::with_capacity(src.corner_uvs.len()),
    };
    let mut merged_uv = HashMap::new();
    for (_, a, b) in short {
        let pa = src.vertices[a as usize];
        let pb = src.vertices[b as usize];
        if (0..3).any(|i| {
            axes[i]
                && (pa[i] * pb[i] <= 0.
                    || pa[i].abs().min(pb[i].abs()) < 2. * (pa[i] - pb[i]).abs())
        }) {
            continue;
        }
        if !incident.contains_key(&(a, b)) {
            continue;
        }
        if protected.contains(&a)
            || protected.contains(&b)
            || busy.contains(&a)
            || busy.contains(&b)
        {
            continue;
        }
        if neighbors[&a].intersection(&neighbors[&b]).count() != 2 {
            continue;
        }
        let new = mul(add(world[a as usize], world[b as usize]), 0.5);
        if neighbors[&a].iter().any(|&v| long.contains(&edge(a, v)))
            || neighbors[&b].iter().any(|&v| long.contains(&edge(b, v)))
        {
            continue;
        }
        let mut ok = true;
        for &fi in vertex_faces[a as usize]
            .iter()
            .chain(&vertex_faces[b as usize])
        {
            let f = &src.faces[fi];
            if f.contains(&a) && f.contains(&b) {
                continue;
            }
            let [x, y, z] = [f[0], f[1], f[2]].map(|v| {
                if v == a || v == b {
                    new
                } else {
                    world[v as usize]
                }
            });
            if dot(cross(sub(y, x), sub(z, x)), face_normals[fi]) <= 1e-20 {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        busy.extend(neighbors[&a].iter().chain(&neighbors[&b]).copied());
        busy.extend([a, b]);
        merge.insert(b, a);
        if !src.corner_uvs.is_empty() {
            merged_uv.insert(a, center([uvs[&a], uvs[&b]].into_iter(), 2));
        }
        out.vertices[a as usize] =
            mul(add(src.vertices[a as usize], src.vertices[b as usize]), 0.5);
        if !out.colors.is_empty() {
            out.colors[a as usize] = std::array::from_fn(|i| {
                ((src.colors[a as usize][i] as u16 + src.colors[b as usize][i] as u16).div_ceil(2))
                    as u8
            });
        }
    }
    for (a, b) in long {
        if merge.contains_key(&a) || merge.contains_key(&b) || !incident.contains_key(&(a, b)) {
            continue;
        }
        mids.insert((a, b), out.vertices.len() as u32);
        out.vertices.push(mul(
            add(src.vertices[a as usize], src.vertices[b as usize]),
            0.5,
        ));
        if !out.normals.is_empty() {
            out.normals.push([0.; 3])
        }
        if !out.colors.is_empty() {
            out.colors.push(std::array::from_fn(|i| {
                ((src.colors[a as usize][i] as u16 + src.colors[b as usize][i] as u16).div_ceil(2))
                    as u8
            }));
        }
    }
    if mids.is_empty() && merge.is_empty() {
        return Ok((src, false));
    }
    if out.vertices.len() as u64 > limits.max_points {
        return Err(Error::Budget("dynamic sculpt vertices"));
    }
    for (fi, f) in std::mem::take(&mut src.faces).into_iter().enumerate() {
        if !f.iter().any(|&v| candidates[v as usize]) {
            out.faces.push(f);
            if !src.corner_uvs.is_empty() {
                out.corner_uvs
                    .extend_from_slice(&src.corner_uvs[fi * 3..fi * 3 + 3]);
            }
            continue;
        }
        let v = [f[0], f[1], f[2]].map(|id| merge.get(&id).copied().unwrap_or(id));
        if v[0] == v[1] || v[1] == v[2] || v[2] == v[0] {
            continue;
        }
        let mid: [Option<u32>; 3] =
            std::array::from_fn(|i| mids.get(&edge(f[i], f[(i + 1) % 3])).copied());
        let mut ids = [
            v[0],
            v[1],
            v[2],
            mid[0].unwrap_or(0),
            mid[1].unwrap_or(0),
            mid[2].unwrap_or(0),
            0,
        ];
        let mut uv = [[0.; 2]; 7];
        if !src.corner_uvs.is_empty() {
            for k in 0..3 {
                uv[k] = merged_uv
                    .get(&v[k])
                    .copied()
                    .unwrap_or(src.corner_uvs[fi * 3 + k]);
            }
            for k in 0..3 {
                uv[3 + k] = std::array::from_fn(|j| (uv[k][j] + uv[(k + 1) % 3][j]) * 0.5);
            }
        }
        if mid.iter().flatten().count() == 2 {
            let a = mid.iter().position(Option::is_none).unwrap();
            let corners = [a, (a + 1) % 3, 3 + (a + 1) % 3, 3 + (a + 2) % 3];
            ids[6] = out.vertices.len() as u32;
            out.vertices.push(center(
                corners.iter().map(|&k| out.vertices[ids[k] as usize]),
                4,
            ));
            if !out.colors.is_empty() {
                out.colors.push(
                    center(
                        corners
                            .iter()
                            .map(|&k| out.colors[ids[k] as usize].map(f64::from)),
                        4,
                    )
                    .map(|v| v.round() as u8),
                );
            }
            if !out.normals.is_empty() {
                out.normals.push([0.; 3])
            }
            uv[6] = center(corners.iter().map(|&k| uv[k]), 4);
        }
        let mut put = |a: usize, b: usize, c: usize| {
            out.faces.push(vec![ids[a], ids[b], ids[c]]);
            if !src.corner_uvs.is_empty() {
                out.corner_uvs.extend([uv[a], uv[b], uv[c]])
            }
        };
        match mid.iter().flatten().count() {
            0 => put(0, 1, 2),
            1 => {
                let a = mid.iter().position(Option::is_some).unwrap();
                let b = (a + 1) % 3;
                let c = (a + 2) % 3;
                put(a, 3 + a, c);
                put(3 + a, b, c);
            }
            2 => {
                let a = mid.iter().position(Option::is_none).unwrap();
                let b = (a + 1) % 3;
                let c = (a + 2) % 3;
                put(c, 3 + c, 3 + b);
                put(a, b, 6);
                put(b, 3 + b, 6);
                put(3 + b, 3 + c, 6);
                put(3 + c, a, 6);
            }
            _ => {
                put(0, 3, 5);
                put(3, 1, 4);
                put(5, 4, 2);
                put(3, 4, 5);
            }
        }
    }
    if !merge.is_empty() {
        let mut remap = vec![0; out.vertices.len()];
        let mut count = 0;
        for (i, v) in remap.iter_mut().enumerate() {
            if !merge.contains_key(&(i as u32)) {
                *v = count as u32;
                out.vertices[count] = out.vertices[i];
                if !out.normals.is_empty() {
                    out.normals[count] = out.normals[i]
                }
                if !out.colors.is_empty() {
                    out.colors[count] = out.colors[i]
                }
                count += 1;
            }
        }
        out.vertices.truncate(count);
        out.colors.truncate(count);
        out.normals.truncate(count);
        for id in out.faces.iter_mut().flatten() {
            *id = remap[*id as usize];
        }
    }
    refresh_normals(&mut out);
    out.validate(limits)?;
    Ok((out, true))
}
