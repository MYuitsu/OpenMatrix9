use lamynus_core::{budget::Limits, geometry::Geometry, identity::{DefinitionId, ObjectId}, model::Document, Error, Result};

pub(in crate::session) fn object_pattern_definitions(document: &Document, ids: &[ObjectId], limits: &Limits) -> Result<Vec<(DefinitionId, u64)>> {
    let mut pending = Vec::new();
    for id in ids {
        let entity = document.entities.get(id).ok_or(Error::Stale("object pattern source"))?;
        pending.push((entity, 0usize));
    }
    let mut definitions = std::collections::BTreeMap::new();
    let mut nodes = 0u64;
    while let Some((entity, depth)) = pending.pop() {
        if depth > limits.max_depth { return Err(Error::Budget("object pattern depth")); }
        nodes = nodes.checked_add(1).ok_or(Error::Overflow("object pattern nodes"))?;
        if nodes > limits.max_nodes { return Err(Error::Budget("object pattern nodes")); }
        if let Geometry::Instance(id) = &entity.geometry {
            let definition = document.definitions.get(id).ok_or(Error::Missing("object pattern definition"))?;
            definitions.insert(*id, definition.revision);
            pending.extend(definition.members.iter().map(|member| (member, depth + 1)));
        }
    }
    Ok(definitions.into_iter().collect())
}

pub(in crate::session) fn check_object_pattern_definitions(document: &Document, definitions: &[(DefinitionId, u64)]) -> Result<()> {
    for (id, revision) in definitions {
        if document.definitions.get(id).map(|definition| definition.revision) != Some(*revision) {
            return Err(Error::Stale("object pattern definition changed"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lamynus_core::model::{Definition, Entity};

    #[test]
    fn object_pattern_definition_guard_tracks_nested_revisions() {
        let leaf = Entity::new("leaf", Geometry::Point([0., 0., 0.]), None);
        let inner = Definition::new("inner", vec![leaf]);
        let inner_id = inner.id;
        let outer = Definition::new("outer", vec![Entity::new("nested", Geometry::Instance(inner_id), None)]);
        let outer_id = outer.id;
        let root = Entity::new("root", Geometry::Instance(outer_id), None);
        let root_id = root.id;
        let mut document = Document::with_template_tolerance("nested pattern");
        document.definitions.insert(inner_id, inner);
        document.definitions.insert(outer_id, outer);
        document.entities.insert(root_id, root);
        let revisions = object_pattern_definitions(&document, &[root_id], &Limits::default()).unwrap();
        assert_eq!(revisions.len(), 2);
        assert!(check_object_pattern_definitions(&document, &revisions).is_ok());
        document.definitions.get_mut(&inner_id).unwrap().revision += 1;
        assert!(check_object_pattern_definitions(&document, &revisions).is_err());
        document.definitions.get_mut(&inner_id).unwrap().revision -= 1;
        document.definitions.remove(&outer_id);
        assert!(check_object_pattern_definitions(&document, &revisions).is_err());
    }
}
