// SPDX-License-Identifier: LGPL-2.1-or-later
//! Persistent, vertex-indexed protection. Never use display colours as storage.
use crate::{Error, Result, geometry::Mesh, model::Extension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SLOT: &str = "lamynus.sculpt.mask";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<'a> {
    topology: [u8; 32],
    weights: &'a str,
}

// Geometry edits keep their mask. A new vertex order or connectivity requires
// explicit transfer. Include polygon lengths to distinguish different splits.
pub(crate) fn topology(mesh: &Mesh) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update((mesh.vertices.len() as u64).to_le_bytes());
    for f in &mesh.faces {
        digest.update((f.len() as u64).to_le_bytes());
        for i in f {
            digest.update(i.to_le_bytes());
        }
    }
    digest.finalize().into()
}

pub fn decode(mesh: &Mesh, ext: &Extension) -> Result<Vec<u8>> {
    if ext.version != 1 {
        return Err(Error::Unsupported("sculpt mask version"));
    }
    let record: Record =
        serde_json::from_str(&ext.payload).map_err(|_| Error::Invalid("sculpt mask record"))?;
    if mesh.vertices.len().checked_mul(2) != Some(record.weights.len())
        || record.topology != topology(mesh)
    {
        return Err(Error::Stale("sculpt mask topology"));
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        _ => Err(Error::Invalid("sculpt mask weights")),
    };
    record
        .weights
        .as_bytes()
        .chunks_exact(2)
        .map(|p| Ok((digit(p[0])? << 4) | digit(p[1])?))
        .collect()
}

pub fn encode(mesh: &Mesh, values: &[u8]) -> Result<Extension> {
    if values.len() != mesh.vertices.len() {
        return Err(Error::Invalid("mask vertex count"));
    }
    const HEX: &[u8] = b"0123456789abcdef";
    let mut weights = String::with_capacity(values.len() * 2);
    for &value in values {
        weights.push(HEX[(value >> 4) as usize] as char);
        weights.push(HEX[(value & 15) as usize] as char);
    }
    let record = Record {
        topology: topology(mesh),
        weights: &weights,
    };
    Ok(Extension {
        version: 1,
        payload: serde_json::to_string(&record)
            .map_err(|_| Error::Invalid("sculpt mask record"))?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Fill,
    Clear,
    Invert,
    Smooth,
    Grow,
    Shrink,
    Sharpen,
    ContrastUp,
    ContrastDown,
    Boundary,
    Cavities,
    Ridges,
}
impl Filter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fill => "Fill mask",
            Self::Clear => "Clear mask",
            Self::Invert => "Invert mask",
            Self::Smooth => "Smooth mask",
            Self::Grow => "Grow mask",
            Self::Shrink => "Shrink mask",
            Self::Sharpen => "Sharpen mask",
            Self::ContrastUp => "Contrast +",
            Self::ContrastDown => "Contrast −",
            Self::Boundary => "Open edges",
            Self::Cavities => "Cavities",
            Self::Ridges => "Ridges",
        }
    }

    pub fn apply(self, mesh: &Mesh, values: &mut [u8]) -> Result<()> {
        if mesh.vertices.len() != values.len() {
            return Err(Error::Invalid("mask vertex count"));
        }
        match self {
            Self::Fill => values.fill(255),
            Self::Clear => values.fill(0),
            Self::Invert => values.iter_mut().for_each(|v| *v = 255 - *v),
            Self::ContrastUp | Self::ContrastDown => {
                let gain = if self == Self::ContrastUp {
                    1.5
                } else {
                    2. / 3.
                };
                for v in values {
                    *v = ((f64::from(*v) - 127.5) * gain + 127.5)
                        .round()
                        .clamp(0., 255.) as u8;
                }
            }
            _ => {
                // Synchronous one-ring filter. Each undirected edge contributes
                // once, including at open borders and on non-manifold seams.
                let mut edges = Vec::new();
                for face in &mesh.faces {
                    for (&i, &j) in face.iter().zip(face.iter().cycle().skip(1)) {
                        if i.max(j) as usize >= values.len() {
                            return Err(Error::Invalid("mask edge"));
                        }
                        edges.push((i.min(j), i.max(j)));
                    }
                }
                edges.sort_unstable();
                if self == Self::Boundary {
                    let mut boundary = vec![0; values.len()];
                    for group in edges.chunk_by(|a, b| a == b) {
                        if let &[(i, j)] = group {
                            boundary[i as usize] = 255;
                            boundary[j as usize] = 255;
                        }
                    }
                    if !boundary.contains(&255) {
                        return Err(Error::Missing("open mesh edges"));
                    }
                    values.copy_from_slice(&boundary);
                    return Ok(());
                }
                edges.dedup();
                if matches!(self, Self::Cavities | Self::Ridges) {
                    return curvature(mesh, values, &edges, self == Self::Ridges);
                }
                let mut stats = values
                    .iter()
                    .map(|v| (u64::from(*v), 1u64, *v, *v))
                    .collect::<Vec<_>>();
                for (a, b) in edges {
                    for (i, j) in [(a, b), (b, a)] {
                        let v = values[j as usize];
                        let s = &mut stats[i as usize];
                        s.0 += u64::from(v);
                        s.1 += 1;
                        s.2 = s.2.min(v);
                        s.3 = s.3.max(v);
                    }
                }
                for (v, (sum, n, min, max)) in values.iter_mut().zip(stats) {
                    let mean = ((sum + n / 2) / n) as u8;
                    *v = match self {
                        Self::Grow => max,
                        Self::Shrink => min,
                        Self::Sharpen => (2 * i16::from(*v) - i16::from(mean)).clamp(0, 255) as u8,
                        Self::Smooth => mean,
                        _ => unreachable!(),
                    };
                }
            }
        }
        Ok(())
    }
}

// Signed one-ring mean curvature proxy in local coordinates. Normalizing
// incident edges makes the response independent of the model's uniform scale.
fn curvature(mesh: &Mesh, values: &mut [u8], edges: &[(u32, u32)], ridges: bool) -> Result<()> {
    use crate::sculpt_levels::{add, cross, dot, mul, sub};
    let mut normals = vec![[0.; 3]; values.len()];
    let mut laplace = vec![([0.; 3], 0u32); values.len()];
    for face in &mesh.faces {
        for (k, &i) in face.iter().enumerate() {
            let i = i as usize;
            let p = mesh.vertices[i];
            let edge = |j: usize| sub(mesh.vertices[face[j % face.len()] as usize], p);
            normals[i] = add(normals[i], cross(edge(k + 1), edge(k + face.len() - 1)));
        }
    }
    for &(a, b) in edges {
        let (a, b) = (a as usize, b as usize);
        let d = sub(mesh.vertices[b], mesh.vertices[a]);
        let len = dot(d, d).sqrt();
        if len <= 1e-12 {
            continue;
        }
        let dir = mul(d, 1. / len);
        laplace[a].0 = add(laplace[a].0, dir);
        laplace[b].0 = sub(laplace[b].0, dir);
        laplace[a].1 += 1;
        laplace[b].1 += 1;
    }
    let sign = if ridges { -1. } else { 1. };
    for ((out, normal), (sum, count)) in values.iter_mut().zip(normals).zip(laplace) {
        let len = dot(normal, normal).sqrt();
        *out = if len > 1e-12 && count > 0 {
            (sign * dot(normal, sum) * 510. / (len * f64::from(count)))
                .round()
                .clamp(0., 255.) as u8
        } else {
            0
        };
    }
    Ok(())
}
