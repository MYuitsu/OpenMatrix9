// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use crate::geometry::Point3;

#[derive(Debug, PartialEq)]
struct Edit {
    vertex: u32,
    values: [Point3; 2],
}

#[derive(Debug, PartialEq)]
pub(super) struct PositionDelta {
    stamps: [SourceStamp; 2],
    revisions: [u64; 2],
    positions: Box<[Edit]>,
    normals: Box<[Edit]>,
}
impl PositionDelta {
    pub(super) fn document(&self) -> DocumentId {
        self.stamps[0].document
    }
    pub(super) fn usage(&self) -> Result<Usage> {
        let edits = self
            .positions
            .len()
            .checked_add(self.normals.len())
            .ok_or(Error::Overflow("sculpt undo edits"))?;
        let mut u = Usage::array::<Edit>(edits)?;
        u.bytes = u
            .bytes
            .checked_add(
                std::mem::size_of::<Self>() as u64 + 2 * std::mem::size_of::<usize>() as u64,
            )
            .ok_or(Error::Overflow("sculpt undo storage"))?;
        Ok(u)
    }
    pub(super) fn apply(&self, doc: &mut Document, redo: bool) -> Result<()> {
        let to = usize::from(redo);
        let from = 1 - to;
        let object = self.stamps[from].object;
        if doc.revision != self.revisions[from] || doc.stamp(object)? != self.stamps[from] {
            return Err(Error::Stale("sculpt undo source"));
        }
        let entity = doc
            .entities
            .get_mut(&object)
            .ok_or(Error::Missing("sculpt undo mesh"))?;
        let Geometry::Mesh(mesh) = &mut entity.geometry else {
            return Err(Error::Stale("sculpt undo topology"));
        };
        for (values, edits) in [
            (&mut mesh.vertices, &self.positions),
            (&mut mesh.normals, &self.normals),
        ] {
            for edit in edits.iter() {
                let value = values
                    .get_mut(edit.vertex as usize)
                    .ok_or(Error::Stale("sculpt undo vertex"))?;
                if *value != edit.values[from] {
                    return Err(Error::Stale("sculpt undo position"));
                }
                *value = edit.values[to];
            }
        }
        doc.revision = self.revisions[to];
        entity.geometry_revision = self.stamps[to].geometry_revision;
        Ok(())
    }
}
impl TransactionCoordinator {
    /// Compact a committed position-only entry after verifying exact reconstruction.
    /// Compound edits, topology changes and dense strokes keep their snapshot entry.
    pub fn compact_sculpt_undo(&mut self, source: SourceStamp) -> Result<bool> {
        self.available()?;
        let Some(entry) = self.undo.last() else {
            return Ok(false);
        };
        if entry.evidence.is_some() || entry.before.len() != 1 || entry.after.len() != 1 {
            return Ok(false);
        }
        let (Some(before), Some(after)) = (
            entry.before.get(&source.document),
            entry.after.get(&source.document),
        ) else {
            return Ok(false);
        };
        if !self
            .world
            .documents
            .get(&source.document)
            .is_some_and(|live| Arc::ptr_eq(live, after))
            || before.stamp(source.object)? != source
        {
            return Ok(false);
        }
        let (Some(old), Some(new)) = (
            before.entities.get(&source.object),
            after.entities.get(&source.object),
        ) else {
            return Ok(false);
        };
        let (Geometry::Mesh(a), Geometry::Mesh(b)) = (&old.geometry, &new.geometry) else {
            return Ok(false);
        };
        if old.extensions != new.extensions
            || a.vertices.len() != b.vertices.len()
            || a.normals.len() != b.normals.len()
            || a.faces != b.faces
            || a.colors != b.colors
            || a.corner_uvs != b.corner_uvs
        {
            return Ok(false);
        }
        let count = |a: &[Point3], b: &[Point3]| a.iter().zip(b).filter(|(x, y)| x != y).count();
        let np = count(&a.vertices, &b.vertices);
        let nn = count(&a.normals, &b.normals);
        if np == 0
            || (np + nn) * std::mem::size_of::<Edit>()
                >= a.vertices.len() * std::mem::size_of::<Point3>()
        {
            return Ok(false);
        }
        let scratch = after
            .storage_usage(&self.limits)?
            .bytes
            .checked_add(Usage::array::<Edit>(np + nn)?.bytes)
            .ok_or(Error::Overflow("sculpt undo compression"))?;
        let physical = self.physical_memory_sampler.and_then(|sample| sample());
        let _lease = self.reserve_external_memory(
            crate::budget::memory::MemoryClass::CpuCache,
            scratch,
            physical,
        )?;
        let diff = |a: &[Point3], b: &[Point3], count| {
            let mut edits = Vec::with_capacity(count);
            for (i, (&p, &q)) in a.iter().zip(b).enumerate() {
                if p != q {
                    edits.push(Edit {
                        vertex: i as u32,
                        values: [p, q],
                    });
                }
            }
            edits.into_boxed_slice()
        };
        let delta = PositionDelta {
            stamps: [source, after.stamp(source.object)?],
            revisions: [before.revision, after.revision],
            positions: diff(&a.vertices, &b.vertices, np),
            normals: diff(&a.normals, &b.normals, nn),
        };
        let mut verify = (**after).clone();
        delta.apply(&mut verify, false)?;
        if &verify != before.as_ref() {
            return Ok(false);
        }
        drop(verify);
        let entry = self.undo.last_mut().expect("history entry verified");
        entry.before.clear();
        entry.after.clear();
        entry.validation_cache = Default::default();
        entry.storage_cache = Default::default();
        entry.sculpt_delta = Some(Arc::new(delta));
        self.undo_capture_generation = u64::MAX;
        Ok(true)
    }
}

#[test]
fn hundred_sparse_strokes_restore_the_exact_document_in_both_directions() {
    use crate::geometry::Mesh;
    let limits = Limits::default();
    let mesh = Mesh {
        vertices: (0..960)
            .map(|i| [(i % 32) as f64, (i / 32) as f64, 0.])
            .collect(),
        faces: (0..29)
            .flat_map(|j| {
                (0..31).map(move |i| {
                    let a = j * 32 + i;
                    vec![a, a + 1, a + 33, a + 32]
                })
            })
            .collect(),
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    let ent = Entity::new("Sculpt", Geometry::Mesh(mesh), None);
    let object = ent.id;
    let mut d = Document::new("sparse");
    let document = d.id;
    d.entities.insert(object, ent);
    let mut c = TransactionCoordinator::new(World::new(vec![d], &limits).unwrap(), limits).unwrap();
    let first = c.world().documents[&document].clone();
    for i in 0..100 {
        let doc = &c.world().documents[&document];
        let source = doc.stamp(object).unwrap();
        let Geometry::Mesh(mut m) = doc.entities[&object].geometry.clone() else {
            unreachable!()
        };
        m.vertices[64 + i][2] += 0.125;
        let request = TransactionRequest::new(
            "Sculpt Brush",
            vec![Mutation::Geometry {
                source,
                geometry: Geometry::Mesh(m),
            }],
        );
        let p = c.prepare(request).unwrap();
        c.commit(p).unwrap();
        assert!(c.compact_sculpt_undo(source).unwrap());
    }
    let last = c.world().documents[&document].clone();
    let retained = c
        .undo
        .iter()
        .map(|e| e.sculpt_delta.as_ref().unwrap().usage().unwrap().bytes)
        .sum::<u64>();
    assert!(retained < 100_000);
    for _ in 0..100 {
        c.undo().unwrap();
    }
    assert_eq!(c.world().documents[&document], first);
    for _ in 0..100 {
        c.redo().unwrap();
    }
    assert_eq!(c.world().documents[&document], last);
}
