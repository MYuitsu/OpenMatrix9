// SPDX-License-Identifier: LGPL-2.1-or-later
//! ExtractBadSrf, Book 1 p.114. Preserve the diagnosed faces for manual repair.
use super::*;
use lamynus_kernel::editing;

fn fault(e: impl std::fmt::Display) -> Error {
    Error::Io(format!("ExtractBadSrf: {e}"))
}

impl Controller {
    pub(in crate::session) fn extract_bad_surfaces(&mut self) -> Result<String> {
        let result = self.extract_bad_batch();
        if result.is_err() {
            self.coordinator.prune_orphaned_brep_representations();
        }
        result
    }
    fn extract_bad_batch(&mut self) -> Result<String> {
        let mut mutations = vec![];
        let mut ids = vec![];
        let mut guards = vec![];
        let limits = self.coordinator.limits();
        let scene = self
            .scene()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("surface scene"))?;
        let mut checked = 0;
        for &id in &self.selection {
            let e = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Stale("surface source"))?;
            let Geometry::Brep(body) = &e.geometry else {
                return Err(Error::Unsupported("select OCCT polysurfaces"));
            };
            if body.topology().faces.len() < 2 {
                continue;
            }
            if !scene
                .objects
                .iter()
                .any(|o| o.root == id && o.leaf == id && o.visible && o.editable)
            {
                return Err(Error::Invalid("surface source is not editable"));
            }
            checked += 1;
            let report = editing::face_faults::inspect(body, limits).map_err(fault)?;
            if report.unresolved {
                return Err(Error::Unsupported(
                    "cannot attribute all errors to individual faces",
                ));
            }
            if report.faces.is_empty() {
                continue;
            }
            if ids.len() + report.faces.len() > 256
                || (ids.len() + report.faces.len()) as u64 > limits.max_outputs
            {
                return Err(Error::Budget("bad surface extraction"));
            }
            let deflection = self.top11_deflection(id)?;
            let mut removed = vec![];
            for (index, diagnostic) in report.faces {
                let part = editing::extract_face(body, index, deflection, limits).map_err(fault)?;
                let (source, guard) = self.reserve_top11_candidate(part)?;
                let mut face = child_entity(e, Geometry::Brep(source));
                face.label = format!(
                    "ExtractBadSrf • {} • {} • {}",
                    index + 1,
                    diagnostic,
                    e.label.chars().take(60).collect::<String>()
                );
                ids.push(face.id);
                removed.push(index);
                mutations.push(Mutation::Insert {
                    document: self.document,
                    entity: face,
                });
                guards.push(guard);
            }
            let source = self.document().stamp(id)?;
            if removed.len() == body.topology().faces.len() {
                mutations.push(Mutation::Delete { source });
            } else {
                let rest =
                    editing::remove_faces(body, &removed, deflection, limits).map_err(fault)?;
                let (geometry, guard) = self.reserve_top11_candidate(rest)?;
                mutations.push(Mutation::Geometry {
                    source,
                    geometry: Geometry::Brep(geometry),
                });
                guards.push(guard);
            }
        }
        if checked == 0 {
            return Err(Error::Missing("select polysurfaces"));
        }
        if ids.is_empty() {
            return Ok("No bad surfaces found".into());
        }
        let count = ids.len();
        self.commit_named_edit("ExtractBadSrf", mutations, Some(ids), Some(&mut guards))?;
        Ok(format!("{count} bad surfaces extracted for repair"))
    }
}
