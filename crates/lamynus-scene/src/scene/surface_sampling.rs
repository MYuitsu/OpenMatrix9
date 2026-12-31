// SPDX-License-Identifier: LGPL-2.1-or-later
//! Parameter grid shared by untrimmed faces, boundary edges and isocurves.
use super::{SURFACE_SAMPLES, display_vector};
use lamynus_core::{
    Result,
    budget::Limits,
    geometry::{NurbsSurface, Point3},
    surface_kernel,
};

// Display deviation in model mm. Never use it as a modeling or snap tolerance.
// Bound both the tensor product and the work on pathological knot vectors.
const CHORD_MM: f64 = 0.002;
const MAX_INTERVALS: usize = 256;

fn uniform([lo, hi]: [f64; 2], count: usize) -> Result<Vec<f64>> {
    let mut values = display_vector(count, "surface parameters")?;
    values.push(lo);
    for i in 1..count - 1 {
        values.push((lo + (hi - lo) * (i as f64 / (count - 1) as f64)).clamp(lo, hi));
    }
    values.push(hi);
    Ok(values)
}

fn spans(surface: &NurbsSurface, axis: usize) -> Result<Vec<f64>> {
    let [lo, hi] = surface.domain[axis];
    let mut values = display_vector(MAX_INTERVALS + 1, "surface knots")?;
    values.push(lo);
    for &k in &surface.knots[axis] {
        if k > lo && k < hi && Some(&k) != values.last() {
            if values.len() == MAX_INTERVALS {
                return uniform([lo, hi], MAX_INTERVALS + 1);
            }
            values.push(k);
        }
    }
    values.push(hi);
    // Keep the existing plane grid. Preserve every profile corner on
    // piecewise linear rails instead of interpolating across a bevel.
    if values.len() == 2 && surface.degree[axis] == 1 {
        return uniform([lo, hi], SURFACE_SAMPLES);
    }
    Ok(values)
}

fn deviation(p: Point3, a: Point3, b: Point3) -> f64 {
    let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
    let [u, v, w] = std::array::from_fn(|i| p[i] - a[i]);
    let len2 = x * x + y * y + z * z;
    let t = if len2 > 0. {
        ((x * u + y * v + z * w) / len2).clamp(0., 1.)
    } else {
        0.
    };
    (u - t * x).hypot(v - t * y).hypot(w - t * z)
}

fn refine(
    values: &mut Vec<f64>,
    cross: &[f64],
    degree: usize,
    evaluate: impl Fn(f64, f64) -> Result<Point3>,
    tolerance: f64,
) -> Result<()> {
    if degree == 1 || values.len() > MAX_INTERVALS {
        return Ok(());
    }
    // Use a common split for the whole strip, including its two boundaries.
    // Cross samples include actual profile knots (e.g. inside and outside radii).
    let error = |lo: f64, hi: f64| -> Result<f64> {
        let mid = lo.midpoint(hi);
        if mid <= lo || mid >= hi {
            return Ok(0.);
        }
        let mut worst = 0.0_f64;
        for &c in cross {
            let a = evaluate(lo, c)?;
            let b = evaluate(hi, c)?;
            worst = worst.max(deviation(evaluate(mid, c)?, a, b));
            // An inflected cubic can pass exactly through its chord midpoint.
            if degree > 2 {
                for t in [lo.midpoint(mid), mid.midpoint(hi)] {
                    worst = worst.max(deviation(evaluate(t, c)?, a, b));
                }
            }
        }
        Ok(worst)
    };
    let mut errors = display_vector(MAX_INTERVALS, "surface deviations")?;
    for pair in values.windows(2) {
        errors.push(error(pair[0], pair[1])?);
    }
    // Split the worst interval first so that a tight bend cannot consume
    // the entire budget before we visit the opposite side of a closed ring.
    while errors.len() < MAX_INTERVALS {
        let Some((i, &worst)) = errors.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) else {
            break;
        };
        if worst <= tolerance {
            break;
        }
        let (lo, hi) = (values[i], values[i + 1]);
        let mid = lo.midpoint(hi);
        values.insert(i + 1, mid);
        errors[i] = error(lo, mid)?;
        errors.insert(i + 1, error(mid, hi)?);
    }
    Ok(())
}

pub(super) fn grid(
    surface: &NurbsSurface,
    interior: bool,
    limits: &Limits,
) -> Result<[Vec<f64>; 2]> {
    // Trim recovery has a separate, fixed admission bound.
    if !interior {
        return Ok([
            uniform(surface.domain[0], SURFACE_SAMPLES)?,
            uniform(surface.domain[1], SURFACE_SAMPLES)?,
        ]);
    }
    let evaluate = surface_kernel::point_evaluator(surface, limits)?;
    let mut u = spans(surface, 0)?;
    let mut v = spans(surface, 1)?;
    let probes = |axis: usize, knots: &[f64]| -> Result<Vec<f64>> {
        let mut p = uniform(surface.domain[axis], 5)?;
        let last = knots.len() - 1;
        let steps = last.min(8);
        p.try_reserve(steps - 1)
            .map_err(|_| lamynus_core::Error::Budget("surface probes"))?;
        for i in 1..steps {
            let k = knots[i * last / steps];
            if !p.contains(&k) {
                p.push(k);
            }
        }
        Ok(p)
    };
    let cu = probes(0, &u)?;
    let cv = probes(1, &v)?;
    refine(&mut u, &cv, surface.degree[0], &evaluate, CHORD_MM)?;
    refine(
        &mut v,
        &cu,
        surface.degree[1],
        |v, u| evaluate(u, v),
        CHORD_MM,
    )?;
    Ok([u, v])
}
