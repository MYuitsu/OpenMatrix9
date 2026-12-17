// SPDX-License-Identifier: LGPL-2.1-or-later
//! The builder and its background worker use the same per-cutter outcome.
use super::*;
use crate::transaction::Cancellation;

fn volume(mesh: &Mesh) -> f64 {
    let o = mesh.vertices[0];
    mesh.faces
        .iter()
        .map(|f| {
            let p = |i: usize| sub(mesh.vertices[f[i] as usize], o);
            dot(p(0), cross(p(1), p(2)))
        })
        .sum::<f64>()
        .abs()
        / 6.
}

/// Commits each cutter to every selected object or none. Failed indices
/// refer to the caller's original cutter order, including when Force is used.
pub fn mesh_boolean_one_by_one(
    mut current: Vec<Mesh>,
    tools: Vec<Mesh>,
    op: BooleanOp,
    mut options: CsgOptions,
    force: bool,
    cancel: &Cancellation,
) -> Result<(Vec<Mesh>, BTreeSet<usize>)> {
    if cancel.is_canceled() {
        return Err(Error::Canceled);
    }
    if current.is_empty() || tools.is_empty() {
        return Err(Error::Invalid("Boolean inputs"));
    }
    let mut failed = BTreeSet::new();
    let count = tools.len();
    for (i, mut tool) in tools.into_iter().enumerate() {
        let mut applied = false;
        for attempt in 0..=usize::from(force) {
            if cancel.is_canceled() {
                return Err(Error::Canceled);
            }
            if attempt == 1 && !tool.vertices.is_empty() {
                let center = mul(
                    tool.vertices.iter().copied().fold([0.; 3], add),
                    1. / tool.vertices.len() as f64,
                );
                for p in &mut tool.vertices {
                    *p = add(center, mul(sub(*p, center), 1.001));
                    p[0] += options.tolerance;
                }
            }
            let mut next = Vec::new();
            let mut faces = 0usize;
            let mut changed = op != BooleanOp::Difference;
            for object in &current {
                let (result, report) =
                    match mesh_boolean_cancellable(object, &tool, op, options, cancel) {
                        Ok(r) => r,
                        Err(Error::Invalid(_)) => break,
                        Err(e) => return Err(e),
                    };
                options.max_work = options
                    .max_work
                    .checked_sub(report.work)
                    .ok_or(Error::Budget("Boolean work"))?;
                if result.faces.is_empty() {
                    break;
                }
                faces = faces
                    .checked_add(result.faces.len())
                    .ok_or(Error::Overflow("Boolean faces"))?;
                if faces > options.max_fragments {
                    return Err(Error::Budget("Boolean output"));
                }
                if !changed {
                    let before = volume(object);
                    changed =
                        before - volume(&result) > options.tolerance.powi(3).max(before * 1e-12);
                }
                next.push(result);
            }
            if changed && next.len() == current.len() {
                current = next;
                applied = true;
                break;
            }
        }
        if !applied {
            failed.insert(i);
        }
    }
    if cancel.is_canceled() {
        return Err(Error::Canceled);
    }
    if failed.len() == count {
        return Err(Error::Invalid("no cutter succeeded, all inputs retained"));
    }
    Ok((current, failed))
}
