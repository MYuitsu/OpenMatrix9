// SPDX-License-Identifier: LGPL-2.1-or-later
//! Central command registry for menu, CMD, repeat, local sessions and History.
//!
//! Resolve typed names, provider codes and feature IDs. Keep the successful
//! command key for the next invocation, independent of its entry point.
use super::*;
pub(crate) mod history;

/// One repeat slot across native tools and interactive sessions. A session
/// code can name an installed provider or the local Curve / Surface tool.
pub(super) enum RepeatCommand {
    Feature(String),
    Session(String),
}

impl RepeatCommand {
    pub(super) fn key(&self) -> &String {
        match self {
            Self::Feature(key) | Self::Session(key) => key,
        }
    }
}

impl Controller {
    pub(super) fn push_recent(&mut self, key: &str) {
        if self.recent.len() == 9 {
            self.recent.pop_front();
        }
        self.recent.push_back(key.to_owned());
        self.recent_revision = self.recent_revision.wrapping_add(1);
    }

    pub(super) fn remember_feature(&mut self, feature: &str) {
        // Box, Sphere and Multi Pipe publish under a shared geometry owner. Keep the specific
        // menu entry (also used by the typed macro) for History and Enter.
        let key = self.invoked_feature.as_deref()
            .filter(|id| (solid::mode_command(id).is_some_and(|(owner, _)| owner == feature)
                || (*id == "SolidGVDMultiPipe" && feature == "LAMYNUS-SOLID-011"))
                && crate::icons::icon_name(id).is_some())
            .unwrap_or(feature)
            .to_owned();
        self.push_recent(&key);
        self.repeat = Some(RepeatCommand::Feature(key));
    }

    pub(super) fn remember_session(&mut self, code: &str, recorded: bool) {
        // Some sessions publish via commit_entity_with_history_inner, which
        // has already appended their feature. Count each completion once.
        let key = match code {
            "ReduceMesh" => "MeshMeshEditToolsCollapseReduceVertexCount",
            _ => code,
        };
        if !recorded && (self.recent_icon_name(key).is_some()
            || self.recent_addon_icon(key).is_some())
        {
            self.push_recent(key);
        }
        self.repeat = Some(RepeatCommand::Session(code.to_owned()));
    }

    /// Seed the session key for routing tests without simulating a geometry commit.
    #[cfg(feature = "test-fixtures")]
    pub fn test_seed_recent_session(&mut self, code: &str) {
        self.remember_session(code, false);
    }

    pub(super) fn session_target(&self, code: &str) -> Option<String> {
        self.icon_target(code, Some(code))
            .filter(|target| target.enabled)
            .map(|target| target.command)
    }

    pub(crate) fn recent_icon_name(&self, code: &str) -> Option<&'static str> {
        crate::icons::icon_name(code).or_else(|| self.addon_icon_aliases.get(code).copied())
    }

    pub(crate) fn recent_addon_icon(&self, code: &str) -> Option<&super::addon_command::AddonMenuCommand> {
        self.addon_menu.iter().find(|entry| entry.code == code)
    }

    pub(super) fn dispatch_shared_jewelry(&mut self, input: &str) -> Option<Result<()>> {
        // Match whole names such as "Gem Map" before parsing "Gem" with
        // trailing macro options. The same precedence applies to menu IDs.
        self.dispatch_shared_gem_edits(input)
            .or_else(|| self.dispatch_shared_gem(input))
            .or_else(|| self.dispatch_shared_pave(input))
            .or_else(|| self.dispatch_shared_gem_basic(input))
            .or_else(|| self.dispatch_shared_gem_cluster(input))
    }
}

/// Settings icons carry milestone IDs while their sessions and saved recipes use Builder codes.
pub(super) fn setting_command_key(feature: &str) -> &str {
    match feature {
        "LAMYNUS-SETTING-006" => super::head_commands::BEZEL_CUTTER,
        id if id.starts_with("LAMYNUS-SETTING-") => crate::icons::command_key_for(id).unwrap_or(id),
        other => other,
    }
}

impl Controller {
    /// Resolves a typed command name through the declared aliases of the implemented commands.
    /// Registry aliases such as `Ln` are part of the record, so typing them must reach the same command.
    pub fn resolve_alias(text: &str) -> Option<&'static str> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("undo") {
            return Some("undo");
        }
        if text.eq_ignore_ascii_case("redo") {
            return Some("redo");
        }
        if let Some(feature) = Self::stl_export_feature(text) {
            return Some(feature);
        }
        if let Some(command) = Self::view_command(text) {
            return Some(command);
        }
        if let Some(command) = super::measure::from_alias(text) {
            return Some(command);
        }
        if let Some(command) = super::annotation::from_alias(text) {
            return Some(command);
        }
        if let Some(command) = super::transform::from_alias(text) {
            return Some(command);
        }
        if let Some(command) = super::head_commands::from_alias(text) {
            return Some(command);
        }
        if let Some(command) = super::settings_commands::from_alias(text) {
            return Some(command);
        }
        if let Some(command) = super::gem_cutters::CutterTool::command_name(text) {
            return Some(command);
        }
        if let Some(command) = super::channel_cutters::RowTool::command_name(text) {
            return Some(command);
        }
        if let Some(command) = super::ring_cutters::RingCutterTool::command_name(text) {
            return Some(command);
        }
        if text.eq_ignore_ascii_case("circle") || text.eq_ignore_ascii_case(super::circle::CIRCLE) {
            return Some(super::circle::CIRCLE);
        }
        if text.eq_ignore_ascii_case("rectangle")
            || text.eq_ignore_ascii_case(super::rect::RECTANGLE)
        {
            return Some(super::rect::RECTANGLE);
        }
        if text.eq_ignore_ascii_case("polyline")
            || text.eq_ignore_ascii_case(super::polyline::POLYLINE)
        {
            return Some(super::polyline::POLYLINE);
        }
        if text.eq_ignore_ascii_case("interpcurve") || text.eq_ignore_ascii_case("interpcrv")
            || text.eq_ignore_ascii_case(super::interp::INTERP)
        {
            return Some(super::interp::INTERP);
        }
        if text.eq_ignore_ascii_case("ellipse")
            || text.eq_ignore_ascii_case(super::ellipse::ELLIPSE)
        {
            return Some(super::ellipse::ELLIPSE);
        }
        if text.eq_ignore_ascii_case("arc") || text.eq_ignore_ascii_case(super::arc::ARC) {
            return Some(super::arc::ARC);
        }
        if text.eq_ignore_ascii_case("arc_startpoint")
            || text.eq_ignore_ascii_case("arc startpoint")
            || text.eq_ignore_ascii_case("arc s") || text.eq_ignore_ascii_case("arcdir")
            || text.eq_ignore_ascii_case("arcdirection")
            || text.eq_ignore_ascii_case(super::arc::ARC_START)
        {
            return Some(super::arc::ARC_START);
        }
        if text.eq_ignore_ascii_case("rebuild")
            || text.eq_ignore_ascii_case(super::rebuild::REBUILD)
        {
            return Some(super::rebuild::REBUILD);
        }
        if text.eq_ignore_ascii_case("fitcrv") || text.eq_ignore_ascii_case(super::fit::FIT) {
            return Some(super::fit::FIT);
        }
        if text.eq_ignore_ascii_case("offset") || text.eq_ignore_ascii_case(super::offset::OFFSET) {
            return Some(super::offset::OFFSET);
        }
        if text.eq_ignore_ascii_case("project")
            || text.eq_ignore_ascii_case(super::project::PROJECT)
        {
            return Some(super::project::PROJECT);
        }
        if text.eq_ignore_ascii_case("blend") || text.eq_ignore_ascii_case(super::blend::BLEND) {
            return Some(super::blend::BLEND);
        }
        if text.eq_ignore_ascii_case("blendcrv")
            || text.eq_ignore_ascii_case(super::blend::BLEND_CRV)
        {
            return Some(super::blend::BLEND_CRV);
        }
        if text.eq_ignore_ascii_case("match") || text.eq_ignore_ascii_case(super::blend::MATCH) {
            return Some(super::blend::MATCH);
        }
        if text.eq_ignore_ascii_case("extractisocurve")
            || text.eq_ignore_ascii_case(super::isocurve::ISOCURVE)
        {
            return Some(super::isocurve::ISOCURVE);
        }
        if text.eq_ignore_ascii_case("pull") || text.eq_ignore_ascii_case(super::pull::PULL) {
            return Some(super::pull::PULL);
        }
        if text.eq_ignore_ascii_case("intersect")
            || text.eq_ignore_ascii_case(super::intersect::INTERSECT)
        {
            return Some(super::intersect::INTERSECT);
        }
        if text.eq_ignore_ascii_case("intersecttwosets")
            || text.eq_ignore_ascii_case(super::intersect_two_sets::INTERSECT_TWO_SETS)
        {
            return Some(super::intersect_two_sets::INTERSECT_TWO_SETS);
        }
        if text.eq_ignore_ascii_case("crv2view")
            || text.eq_ignore_ascii_case(super::crv2view::CRV2VIEW)
        {
            return Some(super::crv2view::CRV2VIEW);
        }
        if text.eq_ignore_ascii_case("crv2viewhistory")
            || text.eq_ignore_ascii_case(super::crv2view::CRV2VIEW_HISTORY)
        {
            return Some(super::crv2view::CRV2VIEW_HISTORY);
        }
        if text.eq_ignore_ascii_case("curvethroughpt")
            || text.eq_ignore_ascii_case(super::through_points::THROUGH_POINTS)
        {
            return Some(super::through_points::THROUGH_POINTS);
        }
        if text.eq_ignore_ascii_case("polygon")
            || text.eq_ignore_ascii_case(super::polygon::POLYGON)
        {
            return Some(super::polygon::POLYGON);
        }
        if text.eq_ignore_ascii_case("helix") || text.eq_ignore_ascii_case(super::helix::HELIX) {
            return Some(super::helix::HELIX);
        }
        if text.eq_ignore_ascii_case("spiral") || text.eq_ignore_ascii_case(super::spiral::SPIRAL) {
            return Some(super::spiral::SPIRAL);
        }
        if text.eq_ignore_ascii_case("divide") || text.eq_ignore_ascii_case(super::divide::DIVIDE) {
            return Some(super::divide::DIVIDE);
        }
        if text.eq_ignore_ascii_case("convert")
            || text.eq_ignore_ascii_case(super::to_lines::TO_LINES)
        {
            return Some(super::to_lines::TO_LINES);
        }
        if text.eq_ignore_ascii_case("extend")
            || text.eq_ignore_ascii_case(super::extend_curve::EXTEND)
        {
            return Some(super::extend_curve::EXTEND);
        }
        if text.eq_ignore_ascii_case("tweencurves")
            || text.eq_ignore_ascii_case(super::tween_curves::TWEEN_CURVES)
        {
            return Some(super::tween_curves::TWEEN_CURVES);
        }
        if text.eq_ignore_ascii_case("continueinterpcrv")
            || text.eq_ignore_ascii_case(super::continue_interp::CONTINUE_INTERP)
        {
            return Some(super::continue_interp::CONTINUE_INTERP);
        }
        if text.eq_ignore_ascii_case("arcblend")
            || text.eq_ignore_ascii_case(super::arc_blend::ARC_BLEND)
        {
            return Some(super::arc_blend::ARC_BLEND);
        }
        if text.eq_ignore_ascii_case("dupedge")
            || text.eq_ignore_ascii_case(super::wireframe::DUP_EDGE)
        {
            return Some(super::wireframe::DUP_EDGE);
        }
        if text.eq_ignore_ascii_case("extractwire")
            || text.eq_ignore_ascii_case("extractwireframe")
            || text.eq_ignore_ascii_case(super::wireframe::EXTRACT_WIRE)
        {
            return Some(super::wireframe::EXTRACT_WIRE);
        }
        if text.eq_ignore_ascii_case("crvstart")
            || text.eq_ignore_ascii_case(super::crv_ends::CRV_START)
        {
            return Some(super::crv_ends::CRV_START);
        }
        if text.eq_ignore_ascii_case("crvend")
            || text.eq_ignore_ascii_case(super::crv_ends::CRV_END)
        {
            return Some(super::crv_ends::CRV_END);
        }
        if text.eq_ignore_ascii_case("interpcrvonsrf")
            || text.eq_ignore_ascii_case(super::interp_on_surface::INTERP_ON_SURFACE)
        {
            return Some(super::interp_on_surface::INTERP_ON_SURFACE);
        }
        if text.eq_ignore_ascii_case("section")
            || text.eq_ignore_ascii_case(super::section::SECTION)
        {
            return Some(super::section::SECTION);
        }
        if text.eq_ignore_ascii_case("revolve")
            || text.eq_ignore_ascii_case(super::revolve::REVOLVE)
        {
            return Some(super::revolve::REVOLVE);
        }
        if text.eq_ignore_ascii_case("curveboolean")
            || text.eq_ignore_ascii_case(super::curve_boolean::CURVE_BOOLEAN)
        {
            return Some(super::curve_boolean::CURVE_BOOLEAN);
        }
        if text.eq_ignore_ascii_case("loft") {
            return Some(super::surface_edit::LOFT);
        }
        if text.eq_ignore_ascii_case("sweep1") {
            return Some(super::surface_edit::SWEEP1);
        }
        if text.eq_ignore_ascii_case("sweep2") {
            return Some(super::surface_edit::SWEEP2);
        }
        if text.eq_ignore_ascii_case("networksrf") {
            return Some(super::surface_edit::NETWORK);
        }
        if text.eq_ignore_ascii_case("patch") {
            return Some(super::surface_edit::PATCH);
        }
        if text.eq_ignore_ascii_case("blendsrf") {
            return Some(super::surface_edit::BLEND);
        }
        if text.eq_ignore_ascii_case("seamsrf") || text.eq_ignore_ascii_case("seam") {
            return Some(super::surface_edit::SEAM);
        }
        if text.eq_ignore_ascii_case("mergesrf") {
            return Some(super::surface_edit::MERGE);
        }
        if text.eq_ignore_ascii_case("matchsrf") {
            return Some(super::surface_edit::MATCH);
        }
        if text.eq_ignore_ascii_case("tweensurfaces") || text.eq_ignore_ascii_case("tween") {
            return Some(super::surface_edit::TWEEN);
        }
        if text.eq_ignore_ascii_case("railrevolve") {
            return Some(super::surface_edit::RAIL_REVOLVE);
        }
        if text.eq_ignore_ascii_case("extendsrf") {
            return Some(super::surface_edit::EXTEND);
        }
        if text.eq_ignore_ascii_case("shrinksrf") {
            return Some(super::surface_edit::SHRINK);
        }
        if text.eq_ignore_ascii_case("unrollsrf") {
            return Some(super::surface_edit::UNROLL);
        }
        if text.eq_ignore_ascii_case("smash")
            || text.eq_ignore_ascii_case(super::surface_edit::SMASH)
        {
            return Some(super::surface_edit::SMASH);
        }
        if text.eq_ignore_ascii_case("refitsrf")
            || text.eq_ignore_ascii_case(super::refit_srf::REFIT)
        {
            return Some(super::refit_srf::REFIT);
        }
        if text.eq_ignore_ascii_case("offsetsrf") {
            return Some(super::surface_edit::OFFSET);
        }
        if text.eq_ignore_ascii_case("planarsrf") {
            return Some(super::surface_edit::PLANAR_CURVES);
        }
        if text.eq_ignore_ascii_case("edgesrf") {
            return Some(super::surface_edit::EDGE_CURVES);
        }
        if text.eq_ignore_ascii_case("heightfield")
            || text.eq_ignore_ascii_case(super::heightfield::HEIGHTFIELD)
        {
            return Some(super::heightfield::HEIGHTFIELD);
        }
        if text.eq_ignore_ascii_case("extrudesurface")
            || text.eq_ignore_ascii_case(super::extrude_surface::EXTRUDE)
        {
            return Some(super::extrude_surface::EXTRUDE);
        }
        if text.eq_ignore_ascii_case("angleisocurve")
            || text.eq_ignore_ascii_case("gvextractisocurve")
            || text.eq_ignore_ascii_case(super::angle_isocurve::ANGLE_ISOCURVE)
        {
            return Some(super::angle_isocurve::ANGLE_ISOCURVE);
        }
        if text.eq_ignore_ascii_case("curvesoftedit")
            || text.eq_ignore_ascii_case("softeditcrv")
            || text.eq_ignore_ascii_case(super::curve_soft_edit::CURVE_SOFT_EDIT)
        {
            return Some(super::curve_soft_edit::CURVE_SOFT_EDIT);
        }
        if text.eq_ignore_ascii_case("crosssectionprofiles")
            || text.eq_ignore_ascii_case("csec")
            || text.eq_ignore_ascii_case(super::cross_section::CROSS_SECTION)
        {
            return Some(super::cross_section::CROSS_SECTION);
        }
        if text.eq_ignore_ascii_case("filletcorners")
            || text.eq_ignore_ascii_case(super::fillet_corners::FILLET_CORNERS)
        {
            return Some(super::fillet_corners::FILLET_CORNERS);
        }
        if text.eq_ignore_ascii_case("silhouette")
            || text.eq_ignore_ascii_case(super::silhouette::SILHOUETTE)
        {
            return Some(super::silhouette::SILHOUETTE);
        }
        if text.eq_ignore_ascii_case("mesh")
            || text.eq_ignore_ascii_case("sketchonmesh")
            || text.eq_ignore_ascii_case("sketch on mesh")
            || text.eq_ignore_ascii_case(super::mesh_curve::MESH_CURVE)
        {
            return Some(super::mesh_curve::MESH_CURVE);
        }
        if text.eq_ignore_ascii_case("createuvcrv")
            || text.eq_ignore_ascii_case(super::uv_curves::CREATE_UV)
        {
            return Some(super::uv_curves::CREATE_UV);
        }
        if text.eq_ignore_ascii_case("applycrv")
            || text.eq_ignore_ascii_case(super::apply_crv::APPLY_CRV)
        {
            return Some(super::apply_crv::APPLY_CRV);
        }
        if text.eq_ignore_ascii_case("offsetcrvonsrf")
            || text.eq_ignore_ascii_case(super::offset_on_surface::OFFSET_ON_SURFACE)
        {
            return Some(super::offset_on_surface::OFFSET_ON_SURFACE);
        }
        if text.eq_ignore_ascii_case("offset normal")
            || text.eq_ignore_ascii_case("offsetnormal")
            || text.eq_ignore_ascii_case(super::offset_normal::OFFSET_NORMAL)
        {
            return Some(super::offset_normal::OFFSET_NORMAL);
        }
        if text.eq_ignore_ascii_case("curvefillet")
            || text.eq_ignore_ascii_case("fillet")
            || text.eq_ignore_ascii_case(super::corner_ops::FILLET)
        {
            return Some(super::corner_ops::FILLET);
        }
        if text.eq_ignore_ascii_case("curvechamfer")
            || text.eq_ignore_ascii_case("chamfer")
            || text.eq_ignore_ascii_case(super::corner_ops::CHAMFER)
        {
            return Some(super::corner_ops::CHAMFER);
        }
        if text.eq_ignore_ascii_case("crvseam")
            || text.eq_ignore_ascii_case(super::crv_seam::CRV_SEAM)
        {
            return Some(super::crv_seam::CRV_SEAM);
        }
        if text.eq_ignore_ascii_case("curve")
            || text.eq_ignore_ascii_case(super::control_curve::CONTROL_CURVE)
        {
            return Some(super::control_curve::CONTROL_CURVE);
        }
        if text.eq_ignore_ascii_case("continuecurve")
            || text.eq_ignore_ascii_case(super::continue_curve::CONTINUE_CURVE)
        {
            return Some(super::continue_curve::CONTINUE_CURVE);
        }
        if text.eq_ignore_ascii_case("polylineonsrf")
            || text.eq_ignore_ascii_case("polylineonsurface")
            || text.eq_ignore_ascii_case("polyline on surface")
            || text.eq_ignore_ascii_case(super::polyline_on_surface::POLYLINE_ON_SURFACE)
        {
            return Some(super::polyline_on_surface::POLYLINE_ON_SURFACE);
        }
        if text.eq_ignore_ascii_case("sketch") || text.eq_ignore_ascii_case(super::sketch::SKETCH) {
            return Some(super::sketch::SKETCH);
        }
        if text.eq_ignore_ascii_case("sketchonsrf")
            || text.eq_ignore_ascii_case("sketchonsurface")
            || text.eq_ignore_ascii_case("sketch on surface")
            || text.eq_ignore_ascii_case(super::sketch_on_surface::SKETCH_ON_SURFACE)
        {
            return Some(super::sketch_on_surface::SKETCH_ON_SURFACE);
        }
        if text.eq_ignore_ascii_case("dupborder")
            || text.eq_ignore_ascii_case(super::dup_border::DUP_BORDER)
        {
            return Some(super::dup_border::DUP_BORDER);
        }
        for descriptor in [Self::line_descriptor(), Self::point_descriptor()] {
            if text.eq_ignore_ascii_case(&descriptor.feature)
                || descriptor
                    .aliases
                    .iter()
                    .any(|alias| text.eq_ignore_ascii_case(alias))
            {
                return Some(if descriptor.feature == LINE {
                    LINE
                } else {
                    POINT
                });
            }
        }
        // The Curve menu shows labels; typing the visible label must reach the same command
        // as clicking the row (LAMYNUS-L2-03-16), including the two rows whose documented script
        // is a shared Matrix sequence (`Curve 2 Views with History`, `Sketch on Mesh`).
        // `Soft Edit` is also a Surface row: the Curve row keeps the shared label here and
        // `resolve_typed_command` hands it to Surface when a surface is selected.
        if let Some(binding) = crate::curve_menu::by_label(text) {
            return Some(binding.feature);
        }
        // Matrix Surface Tools: accept the authored script name (`_Sweep1`, `gvSweepHistory`,
        // ...) and the visible row label, so the menu and the command line reach one row.
        // `Rebuild` is deliberately left to the curve command above: Edit ▸ Rebuild and
        // Others ▸ Rebuild share `_Rebuild`, and the typed path picks by selection.
        if let Some(binding) = crate::surface_menu::by_command_line(text)
            && binding.feature != surface_edit::REBUILD
        {
            return Some(binding.feature);
        }
        if let Some(binding) = crate::surface_menu::by_label(text)
            && binding.feature != surface_edit::REBUILD
        {
            return Some(binding.feature);
        }
        // Upper palettes also expose their catalog keys to CMD. Keep selection-aware
        // aliases above and use the same authored feature as the actual icon.
        let key = text.trim_start_matches('_');
        let code = crate::icons::command_key_for(key)?;
        if code.eq_ignore_ascii_case(key)
            && (crate::menu_catalog::UTILITIES.contains(&code)
                || crate::menu_catalog::MEASURE.contains(&code))
        {
            return crate::icons::feature_for(code);
        }
        None
    }

    /// Resolve a typed name against the current selection.
    ///
    /// The Matrix Curve menu and Surface menu share the labels `Rebuild` and `Soft Edit`
    /// (and the script `_Rebuild`). A surface in the selection gives the Surface row the
    /// command, exactly as clicking that menu row would; a curve in the selection gives the
    /// Curve row the command. Without a matching selection the registry keeps the
    /// selection-free precedence of [`Self::resolve_alias`].
    pub fn resolve_typed_command(&self, text: &str) -> Option<&'static str> {
        let selected = |wanted: fn(&Geometry) -> bool| {
            self.selection.iter().any(|id| {
                self.document()
                    .entities
                    .get(id)
                    .is_some_and(|entity| wanted(&entity.geometry))
            })
        };
        let surface_selected = selected(|geometry| matches!(geometry, Geometry::Surface(_)));
        let curve_selected = selected(|geometry| matches!(geometry, Geometry::Curve(_)));
        if surface_selected && let Some(binding) = crate::surface_menu::by_label(text) {
            return Some(binding.feature);
        }
        if curve_selected && let Some(binding) = crate::curve_menu::by_label(text) {
            return Some(binding.feature);
        }
        Self::resolve_alias(text)
    }

    /// Canonical immediate view commands accepted by the command line.
    pub fn view_command(text: &str) -> Option<&'static str> {
        let text = text.trim().trim_start_matches('_');
        if text.eq_ignore_ascii_case("ShowGrid") { return Some("ShowGrid"); }
        if let Some((command, _)) = crate::viewport_menu::DisplayPreset::command(&text.replace(' ', "")) {
            return Some(command);
        }
        let aliases: &[&str] = match text {
            t if ["Zoom1To1", "Zoom1:1", "Zoom 1:1", "ViewZoomZoom1To1"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_ACTUAL],
            t if ["Zoom1To1Calibrate", "Zoom1:1Calibrate", "Zoom 1:1 Calibrate", "ViewZoomZoom1To1Calibrate"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_CALIBRATE],
            t if ["ZoomDynamic", "Zoom_Dynamic", "Zoom Dynamic", "ViewZoomZoomDynamic", "LAMYNUS-VIEW-004"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_DYNAMIC],
            t if ["ZoomWindow", "Zoom_Window", "Zoom Window", "ViewZoomZoomWindow", "LAMYNUS-VIEW-008"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_WINDOW],
            t if ["Crosshairs", "Set Crosshairs", "OthersSetCrosshairs", "LAMYNUS-VIEW-009"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_CROSSHAIRS],
            t if ["RestoreViewports", "Restore Viewports", "ViewRestoreViewports", "LAMYNUS-VIEW-002"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_RESTORE],
            t if ["SynchronizeViews", "Synchronize Views", "OthersViewSynchronizeViews", "LAMYNUS-VIEW-003"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => &[super::VIEW_SYNC],
            t if t.eq_ignore_ascii_case("ZoomExtents")
                || t.eq_ignore_ascii_case("Zoom_Extents")
                || t.eq_ignore_ascii_case("ZE")
                || t.eq_ignore_ascii_case("ViewZoomZoomExtents") =>
            {
                &["ViewZoomZoomExtents"]
            }
            t if t.eq_ignore_ascii_case("ZoomSelected")
                || t.eq_ignore_ascii_case("Zoom_Selected")
                || t.eq_ignore_ascii_case("LAMYNUS-VIEW-007")
                || t.eq_ignore_ascii_case("ZS")
                || t.eq_ignore_ascii_case("ViewZoomZoomSelected") =>
            {
                &["ViewZoomZoomSelected"]
            }
            t if t.eq_ignore_ascii_case("Home") || t.eq_ignore_ascii_case("ViewHome") => {
                &["ViewHome"]
            }
            t if ["Center", "ViewCenter", "CenterViewport", "Center Viewport", "ViewSetCameraCenterViewport", "LAMYNUS-VIEW-012"]
                .iter().any(|alias| t.eq_ignore_ascii_case(alias)) => {
                &["ViewCenter"]
            }
            _ => return None,
        };
        aliases.first().copied()
    }
}

/// The command an icon runs (see [`Controller::icon_target`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconTarget {
    pub command: String,
    pub enabled: bool,
    /// Provided by an installed add-on rather than built into Lamynus.
    pub addon: bool,
}
impl IconTarget {
    fn builtin(feature: &str, enabled: bool) -> Self {
        Self {
            command: feature.to_owned(),
            enabled,
            addon: false,
        }
    }
}

pub(super) fn is_join_history(name: &str) -> bool {
    ["gvJoinHistory", "JoinHistory", "LAMYNUS-TOOLS-017"]
        .iter()
        .any(|candidate| name.trim().eq_ignore_ascii_case(candidate))
}

impl Controller {
    /// The catalog code an add-on provides for a typed name, feature id or code.
    pub fn addon_code(&self, name: &str) -> Option<String> {
        let key = name
            .trim()
            .trim_start_matches(['!', '_'])
            .trim()
            .to_ascii_lowercase();
        let code = (!key.is_empty())
            .then(|| self.addon_names.get(&key).cloned())
            .flatten()?;
        if code == "TopIconRingRail" {
            return self.addon_names.get("builderringrail").cloned().or(Some(code));
        }
        Some(code)
    }
    /// The add-on command an Lamynus icon names: by the icon's catalog code (Lamynus layout ID),
    /// else by its name as a manifest alias (`Circle`).
    pub fn icon_addon(&self, icon: &str) -> Option<String> {
        crate::icons::command_key_for(icon)
            .and_then(|key| self.addon_code(key))
            .or_else(|| self.addon_code(icon))
    }
    /// What an Lamynus icon runs and whether it is enabled. An enabled add-on that provides the
    /// icon's catalog code runs; otherwise Lamynus's own command (its feature available and its
    /// menu catalog row implemented). `fallback` is a feature the caller found for the icon
    /// by other means.
    pub fn icon_target(&self, icon: &str, fallback: Option<&str>) -> Option<IconTarget> {
        if let Some(code) = self.icon_addon(icon) {
            return Some(IconTarget {
                command: code,
                enabled: true,
                addon: true,
            });
        }
        if matches!(icon, "FileSaveSmall" | "FileSaveSmallAs")
            && let Some(kind) = crate::file_lifecycle::FileKind::from_command(icon)
        {
            return Some(IconTarget::builtin(kind.feature_id(), self.file_operation().is_none()));
        }
        if icon == "FilePrint" {
            return Some(IconTarget::builtin(icon, cfg!(windows) && !self.is_running() && self.file_operation().is_none()));
        }
        if icon == "ViewManager" {
            return Some(IconTarget::builtin("gvViewManager", !self.is_running() && self.file_operation().is_none()));
        }
        if matches!(icon, "FileNotes" | "FileImport" | "FileUserLibrary" | "FileUserLibraryAdd" | "FileStullerSubmit" | "ViewBackgroundBitmapPictureFrame") {
            return Some(IconTarget::builtin(icon, !self.is_running() && self.file_operation().is_none()));
        }
        if let Some(view) = Self::view_command(icon) {
            return Some(IconTarget::builtin(view, Self::availability(view).is_ok()));
        }
        if crate::menu_catalog::UTILITIES.contains(&icon)
            && super::context_presets::ContextPreset::parse(icon).is_some() {
            return Some(IconTarget::builtin(icon, true));
        }
        let curve = crate::curve_menu::by_icon(icon);
        let surface = crate::surface_menu::by_icon(icon);
        let builtin = curve
            .map(|binding| binding.feature)
            .or_else(|| surface.map(|binding| binding.feature))
            .or_else(|| crate::icons::feature_for(icon))
            .or(fallback)
            .or_else(|| {
                let candidate = crate::icons::command_key_for(icon).unwrap_or(icon);
                (crate::offline::command(candidate).is_some()
                    || super::gem_cutters::CutterTool::handles(candidate)
                    || super::channel_cutters::RowTool::handles(candidate)
                    || super::ring_cutters::RingCutterTool::handles(candidate)
                    || candidate == super::head_commands::BEZEL_CUTTER)
                    .then_some(candidate)
            })?;
        let catalog_enabled = curve.is_none_or(crate::curve_menu::CurveMenuBinding::enabled)
            && surface.is_none_or(crate::surface_menu::SurfaceMenuBinding::enabled);
        Some(IconTarget::builtin(
            builtin,
            Self::availability(builtin).is_ok()
                && catalog_enabled
                && icon != "BuilderProfile",
        ))
    }
    /// Menu/icon/F6 gate: a built-in operation or a command an enabled add-on provides.
    pub fn is_available(&self, feature: &str) -> bool {
        if feature == "LAMYNUS-UTIL-001" && self.curve_direction_unavailable().is_some() {
            return false;
        }
        let addon = self.addon_code(feature);
        Self::availability(feature).is_ok() || is_join_history(feature) || addon.is_some()
    }

    /// The application owns the feature gate, even when a provider supplies
    /// the command via an icon key.
    pub(super) fn registered_feature(&self, feature: &str) -> Option<String> {
        self.addon_code(feature).or_else(|| {
            crate::icons::command_key_for(feature)
                .filter(|_| Self::availability(feature).is_ok())
                .and_then(|key| self.addon_code(key))
        })
    }

    /// Menu and CMD share invocation, including top bar actions and presets.
    pub(super) fn invoke_registered_command(&mut self, code: &str, invoked_as: &str) -> Result<DispatchOutcome> {
        if let Some(action) = lamynus_core::top11::Top11Action::from_catalog(code) {
            return self.top11_invoke(action).map(DispatchOutcome::Top11);
        }
        self.run_addon_command(code)?;
        if code == "Builder3dPrinting" && let Some((_, kind)) = [
            ("gvRPSupportCylinder", "cylinder"), ("gvRPSupportLine", "tapered_line"),
            ("gvRPSupport", "blend"),
        ].into_iter().find(|(alias, _)| invoked_as.trim().eq_ignore_ascii_case(alias)) {
            self.set_builder_value("pr_support_type", lamynus_addons::settings::SettingValue::Str(kind.into()))?;
            self.set_builder_value("pr_auto_supports", lamynus_addons::settings::SettingValue::Bool(false))?;
            self.refresh_builder_preview();
        }
        Ok(DispatchOutcome::Command)
    }
}
