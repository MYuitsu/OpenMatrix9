// SPDX-License-Identifier: LGPL-2.1-or-later
//! Sparse attributes of real mesh edges. Face Set IDs are independent of marks.
use super::{FaceSets, polygon_edges, topology};
use crate::{Error, Result, geometry::Mesh, model::Extension};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt::Write};

pub const SLOT: &str = "lamynus.sculpt.edge_marks";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sharp,
    Crease,
    Bevel,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Marks(BTreeMap<[u32; 2], [u8; 3]>);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<'a> {
    topology: [u8; 32],
    edges: &'a str,
}

fn key([a, b]: [u32; 2]) -> [u32; 2] {
    [a.min(b), a.max(b)]
}

impl Marks {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.0.values().any(|v| v[kind as usize] > 0)
    }

    pub fn weight(&self, edge: [u32; 2], kind: Kind) -> u8 {
        self.0.get(&key(edge)).map_or(0, |v| v[kind as usize])
    }

    /// Values use whole percentages. Sharp is a flag, stored as 0 or 100.
    pub fn set(&mut self, edge: [u32; 2], kind: Kind, percent: u8) -> Result<bool> {
        if edge[0] == edge[1] || percent > 100 {
            return Err(Error::Invalid("edge mark"));
        }
        let percent = if kind == Kind::Sharp && percent != 0 {
            100
        } else {
            percent
        };
        let edge = key(edge);
        let old = self.weight(edge, kind);
        if old == percent {
            return Ok(false);
        }
        let values = self.0.entry(edge).or_default();
        values[kind as usize] = percent;
        if *values == [0; 3] {
            self.0.remove(&edge);
        }
        Ok(true)
    }

    pub fn clear(&mut self, kind: Kind) -> usize {
        let mut changed = 0;
        self.0.retain(|_, v| {
            changed += usize::from(v[kind as usize] > 0);
            v[kind as usize] = 0;
            *v != [0; 3]
        });
        changed
    }

    /// Only internal borders between visible groups. A hidden incident
    /// polygon protects the edge, including at non-manifold junctions.
    pub fn mark_borders(
        &mut self,
        mesh: &Mesh,
        sets: &FaceSets,
        kind: Kind,
        percent: u8,
    ) -> Result<usize> {
        if sets.ids.len() != mesh.faces.len() || !(1..=100).contains(&percent) {
            return Err(Error::Invalid("Face Set borders or weight"));
        }
        let mut changed = 0;
        let edges = polygon_edges(mesh);
        for group in edges.chunk_by(|a, b| a.0 == b.0) {
            let (edge, first) = group[0];
            if group
                .iter()
                .any(|&(_, i)| sets.hidden.contains(&sets.ids[i]))
            {
                continue;
            }
            if group.iter().any(|&(_, i)| sets.ids[i] != sets.ids[first]) {
                changed += usize::from(self.set(edge, kind, percent)?);
            }
        }
        Ok(changed)
    }

    pub(super) fn validate(&self, mesh: &Mesh) -> Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }
        let edges = polygon_edges(mesh);
        if self.0.keys().any(|edge| {
            edge[1] as usize >= mesh.vertices.len()
                || edges.binary_search_by_key(edge, |&(pair, _)| pair).is_err()
        }) {
            return Err(Error::Invalid("edge mark outside mesh edges"));
        }
        Ok(())
    }

    pub fn encode(&self, mesh: &Mesh) -> Result<Extension> {
        self.validate(mesh)?;
        // A compact ASCII record avoids an array of JSON nodes per edge.
        let mut data = String::with_capacity(self.0.len().saturating_mul(22));
        for (&[a, b], &[s, c, w]) in &self.0 {
            write!(data, "{a:08x}{b:08x}{s:02x}{c:02x}{w:02x}").expect("write to string");
        }
        let record = Record {
            topology: topology(mesh),
            edges: &data,
        };
        Ok(Extension {
            version: 1,
            payload: serde_json::to_string(&record).map_err(|_| Error::Invalid("edge marks"))?,
        })
    }

    pub fn decode(mesh: &Mesh, ext: &Extension) -> Result<Self> {
        if ext.version != 1 {
            return Err(Error::Unsupported("edge marks version"));
        }
        let record: Record =
            serde_json::from_str(&ext.payload).map_err(|_| Error::Invalid("edge marks record"))?;
        if record.topology != topology(mesh) {
            return Err(Error::Stale("edge marks topology"));
        }
        let data = record.edges;
        if !data.is_ascii()
            || data.len() % 22 != 0
            || data.len() / 22 > mesh.faces.iter().map(Vec::len).sum::<usize>()
        {
            return Err(Error::Invalid("edge marks length"));
        }
        let mut out = Self::default();
        for i in (0..data.len()).step_by(22) {
            let parse = |a, b| {
                u32::from_str_radix(&data[i + a..i + b], 16)
                    .map_err(|_| Error::Invalid("edge marks data"))
            };
            let edge = [parse(0, 8)?, parse(8, 16)?];
            let values = [
                parse(16, 18)? as u8,
                parse(18, 20)? as u8,
                parse(20, 22)? as u8,
            ];
            if edge[0] >= edge[1]
                || !matches!(values[0], 0 | 100)
                || values[1] > 100
                || values[2] > 100
                || values == [0; 3]
                || out.0.insert(edge, values).is_some()
            {
                return Err(Error::Invalid("edge marks entry"));
            }
        }
        out.validate(mesh)?;
        Ok(out)
    }
}
