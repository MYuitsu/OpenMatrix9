// SPDX-License-Identifier: LGPL-2.1-or-later
//! Polygon labels in source order. Zero denotes the unassigned surface.
use crate::{Error, Result, geometry::Mesh, model::Extension, sculpt_mask::topology};
use serde::{Deserialize, Serialize};
use std::fmt::Write;
pub mod edges;
pub mod materials;
mod regions;
pub use regions::SplitBy;
pub const SLOT: &str = "lamynus.sculpt.face_sets";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<'a> {
    topology: [u8; 32],
    ids: &'a str,
    #[serde(default, skip_serializing_if = "str::is_empty")]
    hidden: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Hide(u32),
    Show(u32),
    Isolate(u32),
    ShowAll,
}

/// All sources operate on the original polygons. Occlusion by the camera
/// and the show/hide switches for colour and mask overlays are irrelevant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateFrom {
    Mask { cutoff: u8 },
    Visible,
    Split(SplitBy),
}

impl CreateFrom {
    pub fn select(self, mesh: &Mesh, sets: &FaceSets, mask: Option<&[u8]>) -> Result<Vec<usize>> {
        if sets.ids.len() != mesh.faces.len() {
            return Err(Error::Invalid("face set count"));
        }
        let threshold = match self {
            Self::Visible | Self::Split(_) => None,
            Self::Mask { cutoff } => {
                if !(1..=100).contains(&cutoff) {
                    return Err(Error::Invalid("Mask cutoff must be 1 to 100 percent"));
                }
                let Some(weights) = mask else {
                    return Ok(Vec::new());
                };
                if weights.len() != mesh.vertices.len() {
                    return Err(Error::Invalid("mask vertex count"));
                }
                Some((weights, u64::from(cutoff) * 255))
            }
        };
        let mut selected = Vec::new();
        for (i, face) in mesh.faces.iter().enumerate() {
            if sets.hidden.contains(&sets.ids[i]) {
                continue;
            }
            if let Some((weights, minimum)) = threshold {
                if face.len() < 3 {
                    return Err(Error::Invalid("Face Set polygon"));
                }
                let mut sum = 0u64;
                for &v in face {
                    sum += u64::from(
                        *weights
                            .get(v as usize)
                            .ok_or(Error::Invalid("mask vertex"))?,
                    );
                }
                // Compare before dividing so half of a quad qualifies at 50%.
                if 100 * sum < minimum * face.len() as u64 {
                    continue;
                }
            }
            selected.push(i);
        }
        Ok(selected)
    }
}

#[derive(Default)]
pub struct FaceSets {
    pub ids: Vec<u32>,
    pub hidden: std::collections::BTreeSet<u32>,
}
impl FaceSets {
    pub fn hidden_faces(&self) -> Vec<bool> {
        if self.hidden.is_empty() {
            return Vec::new();
        }
        self.ids.iter().map(|id| self.hidden.contains(id)).collect()
    }
    pub fn change(&mut self, action: Visibility) -> bool {
        match action {
            Visibility::Hide(id) => self.ids.contains(&id) && self.hidden.insert(id),
            Visibility::Show(id) => self.hidden.remove(&id),
            Visibility::ShowAll => std::mem::take(&mut self.hidden).len() != 0,
            Visibility::Isolate(id) => {
                if !self.ids.contains(&id) {
                    return false;
                }
                let others = self.ids.iter().copied().filter(|&i| i != id).collect();
                if self.hidden == others {
                    return false;
                }
                self.hidden = others;
                true
            }
        }
    }
}

pub fn encode(mesh: &Mesh, ids: &[u32]) -> Result<Extension> {
    encode_visibility(mesh, ids, &Default::default())
}
pub fn encode_visibility(
    mesh: &Mesh,
    ids: &[u32],
    hidden: &std::collections::BTreeSet<u32>,
) -> Result<Extension> {
    if mesh.faces.len() != ids.len() {
        return Err(Error::Invalid("face set count"));
    }
    let mut data = String::with_capacity(ids.len().saturating_mul(8));
    for id in ids {
        write!(data, "{id:08x}").expect("write to string");
    }
    let mut flags = String::new();
    for id in hidden {
        write!(flags, "{id:08x}").expect("write to string");
    }
    let record = Record {
        topology: topology(mesh),
        ids: &data,
        hidden: &flags,
    };
    Ok(Extension {
        version: 1,
        payload: serde_json::to_string(&record).map_err(|_| Error::Invalid("face sets"))?,
    })
}
pub fn decode(mesh: &Mesh, ext: &Extension) -> Result<Vec<u32>> {
    Ok(decode_visibility(mesh, ext)?.ids)
}
pub fn decode_visibility(mesh: &Mesh, ext: &Extension) -> Result<FaceSets> {
    if ext.version != 1 {
        return Err(Error::Unsupported("face set version"));
    }
    let record: Record =
        serde_json::from_str(&ext.payload).map_err(|_| Error::Invalid("face set record"))?;
    if mesh.faces.len().checked_mul(8) != Some(record.ids.len())
        || topology(mesh) != record.topology
    {
        return Err(Error::Stale("face set topology"));
    }
    if record.hidden.len() > record.ids.len() || record.hidden.len() % 8 != 0 {
        return Err(Error::Invalid("hidden face set count"));
    }
    let ids = read_ids(record.ids)?;
    let hidden = read_ids(record.hidden)?;
    if hidden.windows(2).any(|w| w[0] >= w[1]) {
        return Err(Error::Invalid("hidden face set order"));
    }
    let hidden: std::collections::BTreeSet<_> = hidden.into_iter().collect();
    if !hidden.is_empty() {
        let mut missing = hidden.clone();
        for id in &ids {
            missing.remove(id);
            if missing.is_empty() {
                break;
            }
        }
        if !missing.is_empty() {
            return Err(Error::Stale("hidden face set ID"));
        }
    }
    Ok(FaceSets { ids, hidden })
}
fn read_ids(data: &str) -> Result<Vec<u32>> {
    data.as_bytes()
        .chunks_exact(8)
        .map(|chunk| {
            chunk.iter().try_fold(0u32, |n, c| {
                let digit = match c {
                    b'0'..=b'9' => c - b'0',
                    b'a'..=b'f' => c - b'a' + 10,
                    _ => return Err(Error::Invalid("face set id")),
                };
                Ok((n << 4) | u32::from(digit))
            })
        })
        .collect()
}

fn polygon_edges(mesh: &Mesh) -> Vec<([u32; 2], usize)> {
    let mut edges = Vec::with_capacity(mesh.faces.iter().map(Vec::len).sum());
    for (i, f) in mesh.faces.iter().enumerate() {
        for (&a, &b) in f.iter().zip(f.iter().cycle().skip(1)) {
            edges.push(([a.min(b), a.max(b)], i));
        }
    }
    edges.sort_unstable();
    edges
}

/// Pairs of faces sharing a real polygon edge. Triangulation diagonals and
/// vertices shared without an edge never join two regions.
pub fn shared_edges(mesh: &Mesh) -> impl Iterator<Item = ([u32; 2], usize, usize)> {
    let edges = polygon_edges(mesh);
    (1..edges.len()).filter_map(move |i| {
        let (e, a) = edges[i - 1];
        let (other, b) = edges[i];
        (e == other && a != b).then_some((e, a, b))
    })
}
pub fn boundary_mask(mesh: &Mesh, ids: &[u32]) -> Result<Vec<u8>> {
    if ids.len() != mesh.faces.len() {
        return Err(Error::Invalid("face set count"));
    }
    let mut mask = vec![0; mesh.vertices.len()];
    for (edge, a, b) in shared_edges(mesh) {
        if ids[a] != ids[b] {
            for v in edge {
                *mask
                    .get_mut(v as usize)
                    .ok_or(Error::Invalid("face set vertex"))? = 255;
            }
        }
    }
    Ok(mask)
}
