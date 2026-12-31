// SPDX-License-Identifier: LGPL-2.1-or-later
//! Utilities > Make 2D Drawing. Options remain private until one transaction publishes.
use super::{CommandContext, Controller, Mutation, measure::MeasurementLabel};
use lamynus_core::{
    Error, Result,
    geometry::{Curve, Geometry},
    layers::{LayerAction, LayerPlan},
    model::{Entity, Layer},
};
use lamynus_scene::{
    make2d::{Layout, Options},
    scene::RenderBuffers,
};
use std::collections::BTreeMap;

pub(crate) const LABELS: [&str; 4] = [
    "Visible Lines",
    "Visible Tangents",
    "Hidden Lines",
    "Hidden Tangents",
];
pub(crate) struct DrawingOptions {
    pub context: CommandContext,
    pub options: Options,
    pub maintain: bool,
    pub layers: [String; 4],
    pub error: Option<String>,
}
impl Controller {
    pub(super) fn begin_make2d(&mut self) -> Result<()> {
        let context = self.context();
        for id in &context.selection {
            match &self
                .document()
                .entities
                .get(id)
                .ok_or(Error::Missing("drawing source"))?
                .geometry
            {
                Geometry::Curve(_)
                | Geometry::Surface(_)
                | Geometry::Brep(_)
                | Geometry::NativeBrep(_) => {}
                Geometry::Mesh(_) => {
                    return Err(Error::Unsupported("Make2D does not accept meshes"));
                }
                _ => {
                    return Err(Error::Unsupported(
                        "Make2D requires curves, surfaces or polysurfaces",
                    ));
                }
            }
        }
        self.drawing_options = Some(DrawingOptions {
            context,
            maintain: false,
            layers: LABELS.map(String::from),
            error: None,
            options: Options {
                layout: Layout::View,
                hidden: false,
                tangents: false,
                rectangle: false,
                aspect: 1.,
            },
        });
        Ok(())
    }
    pub(super) fn submit_make2d(&mut self, input: &str) -> Result<()> {
        let key = input.replace(' ', "").to_ascii_lowercase();
        let draft = self
            .drawing_options
            .as_mut()
            .ok_or(Error::Missing("Make2D"))?;
        match key.as_str() {
            "cancel" | "esc" => self.drawing_options = None,
            "currentview" => draft.options.layout = Layout::View,
            "currentcplane" => draft.options.layout = Layout::Plane,
            "usa" | "4viewusa" => draft.options.layout = Layout::Us,
            "europe" | "4vieweurope" => draft.options.layout = Layout::Europe,
            "hidden" | "createhiddenlines" => draft.options.hidden ^= true,
            "tangents" | "showtangentedges" => draft.options.tangents ^= true,
            "rectangle" | "showviewportrectangle" => draft.options.rectangle ^= true,
            "maintainsourcelayers" => draft.maintain ^= true,
            "restoredefaults" => draft.layers = LABELS.map(String::from),
            "" | "ok" => self.publish_drawing()?,
            _ => return Err(Error::Invalid("Make2D option")),
        }
        Ok(())
    }
    fn publish_drawing(&mut self) -> Result<()> {
        let draft = self
            .drawing_options
            .as_ref()
            .ok_or(Error::Missing("Make2D"))?;
        self.validate_context(&draft.context)?;
        if self.context().selection != draft.context.selection {
            return Err(Error::Stale("Make2D selection"));
        }
        let view = &self.workspace.views[&draft.context.view];
        let doc = self.document();
        let scene = self
            .scene()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("Make2D scene"))?;
        let mut bytes = 0u64;
        let mut sources = vec![];
        for obj in scene
            .objects
            .iter()
            .filter(|o| o.visible && o.root == o.leaf && self.selected().contains(&o.root))
        {
            let n = match obj.buffers.as_ref() {
                RenderBuffers::Curve { points, .. } => points.len() as u64 * 192,
                RenderBuffers::Mesh {
                    vertices,
                    triangles,
                    ..
                } => vertices.len() as u64 * 32 + triangles.len() as u64 * 1024,
                _ => return Err(Error::Invalid("drawing geometry")),
            };
            bytes = bytes.saturating_add(n);
            sources.push(obj);
        }
        if sources.len() != draft.context.selection.len() {
            return Err(Error::Missing("Make2D display geometry"));
        }
        let lim = self.coordinator.limits();
        let max = lim.max_outputs.min(10000) as usize;
        let reserve = self.coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache,
            bytes.saturating_add(max as u64 * 256),
            lamynus_native_owner::physical_memory().map(|p| (p.total_bytes, p.available_bytes)),
            self.scene_cache_usage()?,
        )?;
        let lines = lamynus_scene::make2d::drawing(
            &view.camera,
            view.cplane,
            &sources,
            draft.options,
            doc.effective_tolerance()?.absolute_mm,
            max,
        )?;
        let count = lines.len();
        let mut layers = BTreeMap::new();
        let mut changes = vec![];
        let mut inserts = Vec::with_capacity(count);
        let mut hidden = 0;
        for line in lines {
            let index = 2 * usize::from(line.hidden) + usize::from(line.tangent);
            hidden += usize::from(line.hidden);
            let src = &doc.entities[&line.source];
            let base = src.attributes.layer.and_then(|id| doc.layers.get(&id));
            let (name, color) = if draft.maintain {
                let label = base.map_or("Default", |l| l.name.as_str());
                (
                    format!(
                        "{} {}",
                        label,
                        if line.hidden { "Hidden" } else { "Visible" }
                    ),
                    base.map_or([210, 210, 210, 255], |l| l.color),
                )
            } else {
                let name = draft.layers[index].trim();
                if name.is_empty() || name.len() > 160 || name.chars().any(char::is_control) {
                    return Err(Error::Invalid("drawing layer name"));
                }
                (
                    name.to_string(),
                    if line.hidden {
                        [125, 145, 160, 255]
                    } else {
                        [220, 220, 220, 255]
                    },
                )
            };
            let id = if let Some(id) = layers.get(&name) {
                *id
            } else {
                let mut existing = doc.layers.values().filter(|l| l.name == name);
                let id = if let Some(l) = existing.next() {
                    if existing.next().is_some() {
                        return Err(Error::Invalid("ambiguous drawing layer"));
                    }
                    if !doc.layer_permissions(Some(l.id), false)?.editable
                        || (draft.maintain && l.color != color)
                    {
                        return Err(Error::Permission(
                            "drawing layer unavailable or different source color",
                        ));
                    }
                    l.id
                } else {
                    let layer = Layer::new(name.clone(), color);
                    let id = layer.id;
                    changes.push(Mutation::Layers(Box::new(LayerPlan::capture(
                        &self.coordinator,
                        self.document,
                        LayerAction::Create {
                            layer,
                            make_current: false,
                        },
                        None,
                    )?)));
                    id
                };
                layers.insert(name, id);
                id
            };
            let [start, end] = line.points;
            let mut entity = Entity::new(
                format!("Make2D {}", LABELS[index]),
                Geometry::Curve(Curve::Line {
                    start,
                    end,
                    domain: [0., 1.],
                }),
                Some(id),
            );
            entity.attributes.color = None;
            inserts.push(Mutation::Insert {
                document: self.document,
                entity,
            });
        }
        changes.extend(inserts);
        drop(reserve);
        self.commit_utility_mutations("Make2D", changes)?;
        self.remember_feature("DimensionMake2DDrawing");
        self.drawing_options = None;
        self.last_measurement = Some(MeasurementLabel {
            text: format!(
                "Make2D — {} visible, {hidden} hidden segments from display geometry",
                count - hidden
            ),
            selection_revision: self.selection_revision,
        });
        Ok(())
    }
}
