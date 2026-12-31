// SPDX-License-Identifier: LGPL-2.1-or-later
//! Utilities, Book 1 PDF pp. 108–119. Icon and CMD use one selection stage.
use super::{CommandContext, Controller, context_presets::ContextPreset as Action, measure};
use lamynus_core::{
    Error, Result,
    coords::{LocalFrame, WorldPoint},
    geometry::Geometry,
};

#[derive(Clone)]
pub(crate) struct CenterOptions {
    pub context: CommandContext,
    pub axes: [bool; 3],
    pub local: bool,
}

impl Controller {
    pub(super) fn start_utility(&mut self, action: Action) -> Result<()> {
        if self.file_operation().is_some()
            || self.layer_dialog().is_some()
            || self.addon_session().is_some()
            || self.addon_builder().is_some()
        {
            return Err(Error::Busy);
        }
        if matches!(action, Action::FillMeshHole | Action::AlignMeshVertices) {
            return self.begin_mesh_edit(matches!(action, Action::FillMeshHole));
        }
        if !matches!(action, Action::SelectBad) && self.selection.is_empty() {
            self.utility_pick = Some((self.context(), action));
            return Ok(());
        }
        let (key, report) = match action {
            Action::Make2D => return self.begin_make2d(),
            Action::ApplyMeshUvn(None) => {
                let ctx = self.context();
                let [id] = ctx.selection.as_slice() else {
                    return Err(Error::Invalid("select one mesh"));
                };
                if !matches!(
                    self.document().entities.get(id).map(|e| &e.geometry),
                    Some(Geometry::Mesh(_))
                ) || !self.document().permissions(*id, false)?.editable
                {
                    return Err(Error::Invalid("select one editable mesh"));
                }
                let plane = self.workspace.views[&ctx.view].cplane;
                self.select_objects(&[])?;
                self.utility_pick = Some((ctx, Action::ApplyMeshUvn(Some(plane))));
                return Ok(());
            }
            Action::FillMeshHoles => return self.fill_mesh_holes(None),
            Action::Group | Action::Ungroup | Action::ShowEdges => {
                let key = match action {
                    Action::Group => { self.group_selection()?; "EditGroupsGroup" }
                    Action::Ungroup => { self.ungroup_selection()?; "EditGroupsUnGroup" }
                    _ => { self.inspect_edges(self.selection.clone())?; "AnalyzeEdgeToolsShowEdges" }
                };
                self.remember_feature(key);
                return Ok(());
            }
            Action::Center => {
                self.center_options = Some(CenterOptions {
                    context: self.context(),
                    axes: [true; 3],
                    local: false,
                });
                return Ok(());
            }
            Action::SelectBad => ("AnalyzeDiagnosticsSelectBadObjects", format!("{} bad objects selected", self.select_bad_objects()?)),
            #[cfg(feature="occt-brep")]
            Action::ExtractBadSurface => ("OthersExtractBadSurface", self.extract_bad_surfaces()?),
            Action::CheckObjects => {
                let entries = crate::utilities::diagnosed_entries_for(
                    self.document(),
                    self.coordinator.limits(),
                    Some(&self.selection),
                )?;
                ("AnalyzeDiagnosticsCheck", crate::utilities::summary(&entries))
            }
            Action::MeshFromNurbs => ("MeshFromNURBSObject", format!("{} meshes created", self.mesh_from_nurbs_selected()?)),
            Action::ExtractRenderMesh => {
                ("MeshMeshEditToolsExtractRenderMesh", format!("{} display meshes extracted", self.extract_render_mesh()?))
            }
            _ => return Err(Error::Unsupported("utility command")),
        };
        self.remember_feature(key);
        self.last_measurement = Some(measure::MeasurementLabel {
            text: report,
            selection_revision: self.selection_revision,
        });
        Ok(())
    }

    // Book 1 p.119. Use the published mesh at the active display quality,
    // including each selected block occurrence's accumulated placement.
    fn extract_render_mesh(&mut self) -> Result<usize> {
        use lamynus_core::geometry::Mesh;
        use lamynus_scene::scene::RenderBuffers;
        let scene = self
            .scene
            .as_ref()
            .filter(|s| s.epoch == self.coordinator.epoch())
            .ok_or(Error::Stale("render mesh scene"))?;
        let selected = || {
            scene
                .objects
                .iter()
                .filter(|object| object.visible && self.selection.contains(&object.root))
                .filter_map(|object| match object.buffers.as_ref() {
                    RenderBuffers::Mesh {
                        vertices,
                        triangles,
                        ..
                    } if !triangles.is_empty() => Some((object, vertices, triangles)),
                    _ => None,
                })
        };
        let mut bytes = 0u64;
        let mut count = 0;
        let limits = self.coordinator.limits();
        for (obj, vertices, triangles) in selected() {
            if obj.buffers.is_trim_display_fallback() {
                return Err(Error::Unsupported("trim display fallback"));
            }
            count += 1;
            bytes = bytes
                .saturating_add((vertices.len() as u64).saturating_mul(24))
                .saturating_add((triangles.len() as u64).saturating_mul(48));
            if count as u64 > limits.max_outputs || bytes > limits.max_bytes {
                return Err(Error::Budget("render mesh extraction"));
            }
        }
        if count == 0 {
            return Err(Error::Missing(
                "select a surface, mesh or solid with display triangles",
            ));
        }
        let physical =
            lamynus_native_owner::physical_memory().map(|m| (m.total_bytes, m.available_bytes));
        let reservation = self.coordinator.reserve_external_memory_with_held(
            lamynus_core::budget::memory::MemoryClass::CpuCache,
            bytes,
            physical,
            self.scene_cache_usage()?,
        )?;
        let mut items = Vec::with_capacity(count);
        for (obj, vertices, triangles) in selected() {
            let mesh = Mesh {
                vertices: vertices.clone(),
                faces: triangles.iter().map(|(face, _)| face.to_vec()).collect(),
                normals: vec![],
                colors: vec![],
                corner_uvs: vec![],
            };
            mesh.validate(limits)?;
            items.push(("Extract Render Mesh", Geometry::Mesh(mesh), obj.transform));
        }
        drop(reservation);
        self.commit_placed_geometries(
            "ExtractRenderMesh",
            "Extract Render Mesh",
            items.into_iter(),
        )?;
        Ok(count)
    }

    pub(crate) fn awaiting_uvn_surface(&self) -> bool {
        matches!(self.utility_pick, Some((_, Action::ApplyMeshUvn(Some(_)))))
    }

    pub(crate) fn apply_mesh_uvn(&mut self, target: lamynus_core::identity::ObjectId) -> Result<()> {
        use lamynus_core::{surface_kernel, top11};
        let Some((context, Action::ApplyMeshUvn(Some(plane)))) = &self.utility_pick else {
            return Err(Error::Missing("mesh source"));
        };
        self.validate_context(context)?;
        let source = context.selection[0];
        let doc = self.document();
        let entity = doc
            .entities
            .get(&source)
            .ok_or(Error::Stale("mesh source"))?;
        let target_entity = doc
            .entities
            .get(&target)
            .ok_or(Error::Missing("target surface"))?;
        let (Geometry::Mesh(mesh), Geometry::Surface(surface)) =
            (&entity.geometry, &target_entity.geometry)
        else {
            return Err(Error::Invalid("select an untrimmed NURBS surface"));
        };
        if !doc.permissions(source, false)?.editable || !doc.permissions(target, false)?.selectable
        {
            return Err(Error::Permission("Apply Mesh UVN"));
        }
        let lim = self.coordinator.limits();
        if mesh.vertices.is_empty()
            || mesh.vertices.len().saturating_mul(surface.poles.len()) > 2_000_000
            || mesh.vertices.len() > 100_000
        {
            return Err(Error::Budget("Apply Mesh UVN samples"));
        }
        let mut world = surface.clone();
        for p in &mut world.poles {
            *p = target_entity.placement.point(*p)?;
        }
        let mut mapped = mesh.clone();
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for v in &mut mapped.vertices {
            *v = plane
                .to_local(WorldPoint::try_new(entity.placement.point(*v)?)?)?
                .xyz();
            for k in 0..2 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        let tol = doc.effective_tolerance()?.absolute_mm;
        if (0..2).any(|k| hi[k] - lo[k] <= tol) {
            return Err(Error::Invalid("mesh base has no width or height on CPlane"));
        }
        let inverse = top11::inverse_affine(entity.placement)?;
        let eval = surface_kernel::point_evaluator(&world, lim)?;
        for p in &mut mapped.vertices {
            let uv: [f64; 2] = std::array::from_fn(|k| {
                let [a, b] = world.domain[k];
                (a + (p[k] - lo[k]) / (hi[k] - lo[k]) * (b - a)).clamp(a, b)
            });
            let mut result = eval(uv[0], uv[1])?;
            if p[2] != 0. {
                let normal = surface_kernel::normal(&world, uv[0], uv[1], lim)?;
                let height = if world.reversed { -p[2] } else { p[2] };
                for k in 0..3 {
                    result[k] += height * normal[k];
                }
            }
            *p = inverse.point(result)?;
        }
        lamynus_core::sculpt_levels::refresh_normals(&mut mapped);
        mapped.validate(lim)?;
        let mutation = super::Mutation::Geometry {
            source: doc.stamp(source)?,
            geometry: Geometry::Mesh(mapped),
        };
        self.commit_utility_mutations("ApplyMeshUVN", vec![mutation])?;
        self.remember_feature("MeshApplyMeshUVN");
        self.utility_pick = None;
        Ok(())
    }

    pub(super) fn submit_utility(&mut self, text: &str) -> Result<()> {
        let key = text.to_ascii_lowercase();
        if matches!(key.as_str(), "esc" | "cancel") {
            self.cancel();
            return Ok(());
        }
        if let Some((context, action)) = &self.utility_pick {
            self.validate_context(context)?;
            if !text.is_empty() || self.selection.is_empty() {
                return Err(Error::Missing("select objects and press Enter"));
            }
            if self.awaiting_uvn_surface() {
                if self.selection.len() != 1 {
                    return Err(Error::Invalid("select one target surface"));
                }
                return self.apply_mesh_uvn(*self.selection.first().unwrap());
            }
            let action = *action;
            let old = self.utility_pick.take();
            let result = self.start_utility(action);
            if result.is_err() {
                self.utility_pick = old;
            }
            return result;
        }
        let state = self
            .center_options
            .as_mut()
            .ok_or(Error::Missing("Center Objects"))?;
        if let Some(value) = key.strip_prefix("axes=") {
            if value.is_empty() || !value.chars().all(|c| "xyz".contains(c)) {
                return Err(Error::Invalid("Center axes"));
            }
            state.axes = ['x', 'y', 'z'].map(|c| value.contains(c));
            return Ok(());
        }
        if matches!(key.as_str(), "world" | "cplane") {
            state.local = key == "cplane";
            return Ok(());
        }
        let state = state.clone();
        self.validate_context(&state.context)?;
        if self.context().selection != state.context.selection {
            return Err(Error::Stale("center selection"));
        }
        let ids = state.context.selection.clone();
        let bounds = measure::world_bounds_with_limits(
            self.document(),
            &ids,
            self.coordinator.limits(),
            Some((&self.coordinator, self.scene_cache_usage()?)),
        )?;
        let center = bounds.center();
        let mut destination = center;
        if state.local {
            let plane = self.workspace.views[&state.context.view].cplane;
            let mut xyz = plane.to_local(WorldPoint::try_new(center)?)?.xyz();
            for (v, on) in xyz.iter_mut().zip(state.axes) {
                if on {
                    *v = 0.;
                }
            }
            destination = plane.point(xyz)?;
        } else {
            for (v, on) in destination.iter_mut().zip(state.axes) {
                if on {
                    *v = 0.;
                }
            }
        }
        self.center_options = None;
        let result = match key.as_str() {
            "point" => self.commit_geometry(
                "AnalyzeCenterPoint",
                "Center point",
                Geometry::Point(center),
            ),
            "move" => self
                .top11_invoke(lamynus_core::top11::Top11Action::Move)
                .and_then(|_| self.top11_accept_point(center))
                .map(|_| ()),
            "" | "movetozero" if state.axes.iter().any(|&v| v) => {
                self.center_by_delta(ids, std::array::from_fn(|i| destination[i] - center[i]))
                    .map(|()| { self.finish_feature_command("AnalyzeCenterPoint"); })
            }
            _ => Err(Error::Invalid("Center Objects option or axes")),
        };
        if result.is_err() && !self.is_running() {
            self.center_options = Some(state);
        }
        result
    }
}
