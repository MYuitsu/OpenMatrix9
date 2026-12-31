// SPDX-License-Identifier: LGPL-2.1-or-later
//! Dense, closed, untextured solids. Keep admission and validation in Lamynus.
use super::*;
use golf_boolmesh::prelude::{BooleanError, Manifold, OpType, compute_boolean};

fn operand(mesh: &Mesh, origin: Point3, scale: f64) -> Result<Manifold> {
    let positions: Vec<_> = mesh
        .vertices
        .iter()
        .flat_map(|&p| mul(sub(p, origin), scale.recip()))
        .collect();
    let indices: Vec<_> = mesh.faces.iter().flatten().map(|&i| i as usize).collect();
    Manifold::new(&positions, &indices).map_err(|_| Error::Invalid("CSG manifold input"))
}

fn bounds(mesh: &Mesh, face: &[u32]) -> Bounds {
    Bounds::of(face.iter().map(|&i| mesh.vertices[i as usize]))
}

pub(super) fn compute(
    a: &Mesh,
    b: &Mesh,
    op: BooleanOp,
    options: CsgOptions,
    origin: Point3,
    scale: f64,
    budget: &mut Budget,
) -> Result<(Mesh, CsgReport)> {
    let count = a.faces.len() + b.faces.len();
    let index = Index::new(b.faces.iter().map(|f| bounds(b, f)).collect(), budget)?;
    let mut pairs = 0;
    for face in &a.faces {
        let n = index
            .overlapping(bounds(a, face).expanded(options.tolerance), budget)?
            .len();
        budget.spend(n.saturating_mul(32))?;
        pairs += n;
    }
    budget.spend(count.saturating_mul(16))?;
    let operation = match op {
        BooleanOp::Difference => OpType::Subtract,
        BooleanOp::Union => OpType::Add,
        BooleanOp::Intersection => OpType::Intersect,
    };
    // The library owns scratch memory only. Never publish a partial cut.
    let output = std::panic::catch_unwind(|| {
        let lhs = operand(a, origin, scale)?;
        let rhs = operand(b, origin, scale)?;
        match compute_boolean(&lhs, &rhs, operation) {
            Ok(m) => Ok(Some(m)),
            Err(BooleanError::Empty) => Ok(None),
            Err(_) => Err(Error::Invalid("CSG manifold intersection")),
        }
    })
    .map_err(|_| Error::Invalid("CSG manifold computation"))??;
    budget.spend(0)?;
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    if let Some(m) = output {
        if m.nf > options.max_fragments || m.hs.len() != 3 * m.nf || !m.is_manifold() {
            return Err(Error::Invalid("CSG manifold output"));
        }
        budget.spend(m.nf)?;
        mesh.vertices = m.ps.iter().map(|p| p.to_array()).collect();
        mesh.faces =
            m.hs.chunks_exact(3)
                .map(|t| t.iter().map(|e| e.tail as u32).collect())
                .collect();
        topology(&mesh, false)?;
        improve_slivers(&mut mesh, budget)?;
        topology(&mesh, false)?;
        // Test actual intersections at numerical precision. The document
        // modelling tolerance is not a minimum gap between adjacent facets.
        let eps = (options.tolerance / scale).min(1e-10);
        verify_embedding(&mesh, eps, budget)?;
        for v in &mut mesh.vertices {
            *v = add(origin, mul(*v, scale));
        }
        mesh.validate(&Limits::default())?;
    }
    budget.spend(0)?;
    let report = CsgReport {
        input_triangles: count,
        candidate_pairs: pairs,
        output_triangles: mesh.faces.len(),
        work: budget.initial - budget.remaining,
        ..CsgReport::default()
    };
    Ok((mesh, report))
}

/// A near-collinear split on an otherwise planar patch can flip when
/// written to a single-precision mesh. Retriangulate convex coplanar pairs
/// across their other diagonal, preserving all original vertices.
fn improve_slivers(mesh: &mut Mesh, budget: &mut Budget) -> Result<()> {
    let vertices = &mesh.vertices;
    let normal = |a: u32, b: u32, c: u32| {
        let p = vertices[a as usize];
        cross(sub(vertices[b as usize], p), sub(vertices[c as usize], p))
    };
    let length = |a: u32, b: u32| norm(sub(vertices[a as usize], vertices[b as usize]));
    let mut pending = vec![];
    for (i, face) in mesh.faces.iter().enumerate() {
        let (mut a, mut b, mut c) = (face[0], face[1], face[2]);
        let (ab, bc, ca) = (length(a, b), length(b, c), length(c, a));
        if ab > bc && ab >= ca {
            (a, b, c) = (c, a, b);
        } else if ca > bc {
            (a, b, c) = (b, c, a);
        }
        if norm(normal(a, b, c)) < length(b, c) * f32::EPSILON as f64 {
            pending.push((i, a, b, c));
        }
    }
    if pending.is_empty() {
        return Ok(());
    }
    budget.spend(mesh.faces.len().saturating_mul(6))?;
    let mut edges = BTreeMap::new();
    for (i, f) in mesh.faces.iter().enumerate() {
        for j in 0..3 {
            edges.insert((f[j], f[(j + 1) % 3]), (i, f[(j + 2) % 3]));
        }
    }
    let mut changed = BTreeSet::new();
    for (i, a, b, c) in pending {
        let Some(&(j, d)) = edges.get(&(c, b)) else {
            continue;
        };
        if changed.contains(&i) || changed.contains(&j) || edges.contains_key(&(a, d)) {
            continue;
        }
        let old = normal(a, b, c);
        let other = normal(d, c, b);
        let area = norm(other);
        if area == 0.
            || dot(old, other) < (1. - 1e-10) * norm(old) * area
            || dot(other, sub(vertices[a as usize], vertices[b as usize])).abs() > area * 1e-13
        {
            continue;
        }
        let cutoff = norm(old) * area;
        if dot(normal(a, b, d), other) > cutoff && dot(normal(a, d, c), other) > cutoff {
            mesh.faces[i] = vec![a, b, d];
            mesh.faces[j] = vec![a, d, c];
            edges.insert((a, d), (j, c));
            edges.insert((d, a), (i, b));
            changed.extend([i, j]);
        }
    }
    Ok(())
}
