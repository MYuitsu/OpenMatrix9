// SPDX-License-Identifier: LGPL-2.1-or-later
//! Optional per-polygon material references for Sculpt. Index zero inherits
//! the mesh material. These assignments do not replace its render attributes.
use super::{read_ids, topology};
use crate::{Error, Result, geometry::Mesh, identity::MaterialId, model::Extension};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt::Write};

pub const SLOT: &str = "lamynus.sculpt.face_materials";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<'a> {
    topology: [u8; 32],
    palette: Vec<MaterialId>,
    indices: &'a str,
}

pub fn encode(mesh: &Mesh, values: &[Option<MaterialId>]) -> Result<Extension> {
    if mesh.faces.len() != values.len() {
        return Err(Error::Invalid("face material count"));
    }
    let mut palette = Vec::new();
    let mut lookup = BTreeMap::new();
    let mut indices = String::with_capacity(values.len().saturating_mul(8));
    for &material in values {
        let index = match material {
            Some(id) if id.is_nil() => return Err(Error::Invalid("face material identity")),
            Some(id) => *lookup.entry(id).or_insert_with(|| {
                palette.push(id);
                palette.len()
            }),
            None => 0,
        };
        let index = u32::try_from(index).map_err(|_| Error::Overflow("face material palette"))?;
        write!(indices, "{index:08x}").expect("write to string");
    }
    let record = Record {
        topology: topology(mesh),
        palette,
        indices: &indices,
    };
    Ok(Extension {
        version: 1,
        payload: serde_json::to_string(&record).map_err(|_| Error::Invalid("face materials"))?,
    })
}

pub fn decode(mesh: &Mesh, ext: &Extension) -> Result<Vec<Option<MaterialId>>> {
    if ext.version != 1 {
        return Err(Error::Unsupported("face material version"));
    }
    let record: Record =
        serde_json::from_str(&ext.payload).map_err(|_| Error::Invalid("face material record"))?;
    if mesh.faces.len().checked_mul(8) != Some(record.indices.len())
        || record.topology != topology(mesh)
    {
        return Err(Error::Stale("face material topology"));
    }
    if record.palette.len() > mesh.faces.len() || record.palette.iter().any(|id| id.is_nil()) {
        return Err(Error::Invalid("face material palette"));
    }
    read_ids(record.indices)?
        .into_iter()
        .map(|i| {
            if i == 0 {
                return Ok(None);
            }
            record
                .palette
                .get(i as usize - 1)
                .copied()
                .map(Some)
                .ok_or(Error::Invalid("face material index"))
        })
        .collect()
}
