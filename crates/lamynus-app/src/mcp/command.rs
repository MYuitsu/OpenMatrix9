// SPDX-License-Identifier: LGPL-2.1-or-later
//! MCP command, dispatch, click and selection tools.
use super::{NO_DOCUMENT, Server, message, point3, required_str};
use crate::session::{Controller, DispatchOutcome, InvocationOrigin};
use lamynus_core::identity::ObjectId;
use serde_json::{Value, json};

impl Server {
    pub(super) fn controller(&mut self) -> Result<&mut Controller, String> {
        self.controller.as_mut().ok_or_else(|| NO_DOCUMENT.into())
    }

    pub(super) fn command(&mut self, text: &str) -> Result<Value, String> {
        let outcome = {
            let controller = self.controller()?;
            controller.submit_effect(text)
        };
        let events = self.drain_events();
        let result = match outcome {
            Ok(DispatchOutcome::Command) => json!({"ok": true}),
            Ok(DispatchOutcome::Top11(result)) => json!({"ok": true, "message": result.message()}),
            Ok(DispatchOutcome::File(_)) => json!({
                "ok": true,
                "file": "file commands need a dialog; use lamynus_open / lamynus_save / lamynus_report"
            }),
            Ok(DispatchOutcome::StlExport) => json!({
                "ok": true,
                "stl": "selection ready; call lamynus_export_stl with a destination path"
            }),
            Err(error) => json!({"ok": false, "error": error.to_string()}),
        };
        Ok(json!({"result": result, "events": events, "state": self.snapshot(50)}))
    }

    pub(super) fn dispatch(&mut self, args: &Value) -> Result<Value, String> {
        let feature = required_str(args, "feature")?.to_owned();
        let origin = match args.get("origin").and_then(Value::as_str).unwrap_or("menu") {
            "menu" => InvocationOrigin::Menu,
            "cmd" => InvocationOrigin::Cmd,
            "f6" => InvocationOrigin::F6,
            "builder" => InvocationOrigin::Builder,
            other => {
                return Err(format!(
                    "origin must be menu, cmd, f6 or builder (got `{other}`)"
                ));
            }
        };
        let outcome = {
            let controller = self.controller()?;
            controller.dispatch_effect(&feature, origin)
        };
        let events = self.drain_events();
        let result = match outcome {
            Ok(_) => json!({"ok": true}),
            Err(error) => json!({"ok": false, "error": error.to_string()}),
        };
        Ok(json!({"result": result, "events": events, "state": self.snapshot(50)}))
    }

    pub(super) fn point(&mut self, args: &Value) -> Result<Value, String> {
        let point = args
            .get("point")
            .and_then(point3)
            .ok_or("`point` must be three finite numbers [x, y, z]")?;
        let outcome = {
            let controller = self.controller()?;
            controller.accept_world_point(point)
        };
        let events = self.drain_events();
        let result = match outcome {
            Ok(()) => json!({"ok": true}),
            Err(error) => json!({"ok": false, "error": error.to_string()}),
        };
        Ok(json!({"result": result, "events": events, "state": self.snapshot(50)}))
    }

    pub(super) fn select(&mut self, args: &Value) -> Result<Value, String> {
        let clear = args.get("clear").and_then(Value::as_bool).unwrap_or(false);
        let clear_sub = args
            .get("clear_subobjects")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let has_object_target = args.get("ids").is_some()
            || args.get("labels").is_some()
            || args.get("all").and_then(Value::as_bool).unwrap_or(false);
        let subobjects = args.get("subobjects").and_then(Value::as_array);
        if clear {
            let controller = self.controller()?;
            controller.clear_selection();
            controller.clear_subselection();
            return Ok(self.snapshot(50));
        }
        if !has_object_target && !clear_sub && subobjects.is_none() {
            return Err("give `ids`, `labels`, `all: true`, `clear: true`, `clear_subobjects: true` or `subobjects`".into());
        }
        if clear_sub {
            self.controller()?.clear_subselection();
        }
        if has_object_target {
            let ids = self.selection_ids(args)?;
            self.controller()?.select_objects(&ids).map_err(message)?;
        }
        if let Some(items) = subobjects {
            let append = args
                .get("append_subobjects")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut resolved = Vec::with_capacity(items.len());
            {
                let controller = self.controller.as_ref().ok_or(NO_DOCUMENT)?;
                for item in items {
                    resolved.push(resolve_subobject(controller, item)?);
                }
            }
            let controller = self.controller()?;
            if !append {
                controller.clear_subselection();
            }
            for (root, subset) in resolved {
                controller.select_subobject(root, subset).map_err(message)?;
            }
        }
        Ok(self.snapshot(50))
    }

    pub(super) fn selection_ids(&self, args: &Value) -> Result<Vec<ObjectId>, String> {
        if let Some(list) = args.get("ids").and_then(Value::as_array) {
            return list
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .ok_or_else(|| "`ids` entries must be strings".to_owned())
                        .and_then(parse_id)
                })
                .collect();
        }
        if let Some(labels) = args.get("labels").and_then(Value::as_array) {
            let controller = self.controller.as_ref().ok_or(NO_DOCUMENT)?;
            let document = controller.document();
            let mut ids = Vec::new();
            for label in labels {
                let label = label
                    .as_str()
                    .ok_or_else(|| "`labels` entries must be strings".to_owned())?;
                let matches: Vec<ObjectId> = document
                    .entities
                    .values()
                    .filter(|entity| entity.label == label)
                    .map(|entity| entity.id)
                    .collect();
                match matches.as_slice() {
                    [] => return Err(format!("no object labelled `{label}`")),
                    [id] => ids.push(*id),
                    many => {
                        return Err(format!(
                            "label `{label}` is ambiguous; use one of: {}",
                            many.iter()
                                .map(|id| id.to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                }
            }
            return Ok(ids);
        }
        if args.get("all").and_then(Value::as_bool).unwrap_or(false) {
            let controller = self.controller.as_ref().ok_or(NO_DOCUMENT)?;
            let scene = controller.scene().ok_or("no scene")?;
            let mut ids: Vec<ObjectId> = Vec::new();
            for object in &scene.objects {
                if object.selectable && object.has_pick_geometry() && !ids.contains(&object.root) {
                    ids.push(object.root);
                }
            }
            return Ok(ids);
        }
        Err("give `ids`, `labels`, `all: true` or `clear: true`".into())
    }

    pub(super) fn undo_redo(&mut self, undo: bool) -> Result<Value, String> {
        {
            let controller = self.controller()?;
            if undo {
                controller.undo()
            } else {
                controller.redo()
            }
        }
        .map_err(message)?;
        let events = self.drain_events();
        Ok(json!({"events": events, "state": self.snapshot(50)}))
    }
}

fn parse_id(text: &str) -> Result<ObjectId, String> {
    uuid::Uuid::parse_str(text.trim())
        .map(ObjectId)
        .map_err(|_| format!("invalid object id `{text}`"))
}

fn resolve_subobject(
    controller: &Controller,
    item: &Value,
) -> Result<(ObjectId, lamynus_scene::scene::Subelement), String> {
    use lamynus_core::geometry::Geometry;
    use lamynus_scene::scene::Subelement;

    let document = controller.document();
    let root = if let Some(id) = item.get("id").and_then(Value::as_str) {
        parse_id(id)?
    } else if let Some(label) = item.get("label").and_then(Value::as_str) {
        let matches: Vec<ObjectId> = document
            .entities
            .values()
            .filter(|entity| entity.label == label)
            .map(|entity| entity.id)
            .collect();
        match matches.as_slice() {
            [] => return Err(format!("no object labelled `{label}`")),
            [id] => *id,
            _ => return Err(format!("label `{label}` is ambiguous; pass `id`")),
        }
    } else {
        return Err("subobject entry requires `id` or `label`".into());
    };

    let entity = document
        .entities
        .get(&root)
        .ok_or_else(|| format!("unknown object `{root}`"))?;
    let kind = required_str(item, "kind")?;

    let subset = match kind {
        "brep_edge" | "brep_face" | "brep_vertex" => {
            let uuid = if let Some(sub_id) = item.get("sub_id").and_then(Value::as_str) {
                uuid::Uuid::parse_str(sub_id.trim())
                    .map_err(|_| format!("invalid `sub_id` `{sub_id}`"))?
            } else if let Some(index) = item.get("index").and_then(Value::as_u64) {
                let Geometry::Brep(brep) = &entity.geometry else {
                    return Err(format!("object `{root}` is not a B-rep"));
                };
                let topo = brep.topology();
                let list = match kind {
                    "brep_face" => &topo.faces,
                    "brep_edge" => &topo.edges,
                    _ => &topo.vertex_ids,
                };
                let idx = usize::try_from(index).map_err(|_| "subobject index out of range")?;
                *list
                    .get(idx)
                    .ok_or_else(|| format!("{kind} index {index} out of bounds (len {})", list.len()))?
            } else {
                return Err(format!("{kind} requires `sub_id` or `index`"));
            };
            match kind {
                "brep_face" => Subelement::BrepFace(uuid),
                "brep_edge" => Subelement::BrepEdge(uuid),
                _ => Subelement::BrepVertex(uuid),
            }
        }
        "mesh_face" => Subelement::MeshFace(required_u32(item, "index")?),
        "mesh_vertex" => Subelement::MeshVertex(required_u32(item, "index")?),
        "cloud_point" => Subelement::CloudPoint(required_u32(item, "index")?),
        "mesh_edge" => Subelement::MeshEdge {
            a: required_u32(item, "a")?,
            b: required_u32(item, "b")?,
        },
        other => return Err(format!("unsupported subobject kind `{other}`")),
    };
    Ok((root, subset))
}

fn required_u32(item: &Value, key: &str) -> Result<u32, String> {
    let value = item
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing non-negative integer `{key}`"))?;
    u32::try_from(value).map_err(|_| format!("`{key}` exceeds u32 range"))
}
