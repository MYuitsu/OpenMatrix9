// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
#[derive(Debug, Clone, Default)]
pub struct MeasureOptions {
    pub continuous: bool,
    pub ortho: bool,
    pub iso: Option<(bool, f64)>,
}
pub(super) fn constrain_point(p: &MeasurePending, point: Point3) -> Result<Point3> {
    if !p.options.ortho
        || p.points.is_empty()
        || (p.feature == ANGLE && p.points.len().is_multiple_of(2))
    {
        return Ok(point);
    }
    use lamynus_core::coords::{LocalFrame, LocalPoint, WorldPoint};
    let a = p
        .plane
        .to_local(WorldPoint::try_new(*p.points.last().unwrap())?)?
        .xyz();
    let mut b = p.plane.to_local(WorldPoint::try_new(point)?)?.xyz();
    let axis = (0..3)
        .max_by(|i, j| (b[*i] - a[*i]).abs().total_cmp(&(b[*j] - a[*j]).abs()))
        .unwrap();
    for i in 0..3 {
        if i != axis {
            b[i] = a[i];
        }
    }
    Ok(p.plane.to_world(LocalPoint::try_new(b)?)?.xyz())
}
pub(super) fn gem_weights(
    document: &Document,
    entity: &lamynus_core::model::Entity,
    summary: &mut ObjectSummary,
    path: &mut Vec<lamynus_core::identity::DefinitionId>,
) {
    if let Some(gem) = entity.extensions.get(GEM_EXTENSION_SLOT) {
        summary.gems += 1;
        let weight = serde_json::from_str::<serde_json::Value>(&gem.payload)
            .ok()
            .and_then(|v| v.get("carat").and_then(|v| v.as_f64()));
        match weight {
            Some(v) if v.is_finite() && v >= 0. && (summary.known_carats + v).is_finite() => {
                summary.known_carats += v
            }
            _ => summary.gems_without_weight += 1,
        }
    }
    if let Geometry::Instance(id) = entity.geometry {
        if path.contains(&id) {
            return;
        }
        if let Some(def) = document.definitions.get(&id) {
            path.push(id);
            for member in &def.members {
                gem_weights(document, member, summary, path);
            }
            path.pop();
        }
    }
}
impl Controller {
    pub(super) fn selected_circle_radius_available(&self) -> bool {
        self.selected_single_curve()
            .is_ok_and(|c| matches!(c, Curve::Circle { .. }))
    }
    pub(super) fn selected_surface_available(&self) -> bool {
        let ids = self.selected_ordered();
        ids.len() == 1
            && self
                .document()
                .entities
                .get(&ids[0])
                .is_some_and(|e| matches!(e.geometry, Geometry::Surface(_)))
    }
    pub(super) fn selected_single_curve(&self) -> Result<Curve> {
        let ids = self.selected_ordered();
        if ids.len() != 1 {
            return Err(Error::Invalid("one curve selection"));
        }
        Ok(selected_curves(self.document(), &ids)?.remove(0))
    }
    pub(super) fn curvature_at_pick(&self, point: Point3) -> Result<Measurement> {
        let c = self.selected_single_curve()?;
        let (f, _, _) = lamynus_core::curve_surface_ops::closest_point_on_curve(
            &c,
            point,
            self.coordinator.limits(),
        )?;
        self.curvature_at_fraction(f)
    }
    pub fn curvature_at_fraction(&self, f: f64) -> Result<Measurement> {
        let c = self.selected_single_curve()?;
        let r = lamynus_core::measure_geometry::curvature_radius(&c, f, self.coordinator.limits())?;
        Ok(Measurement::new(
            RADIUS,
            &format!(
                "Local curvature radius at station {}",
                Measurement::format_value(f)
            ),
            r,
            MeasureUnit::Millimetre,
        ))
    }
    pub(super) fn measure_option_input(
        &mut self,
        p: &mut MeasurePending,
        text: &str,
    ) -> Option<Result<()>> {
        let (key, value) = text.split_once('=').unwrap_or((text, ""));
        match key.to_ascii_lowercase().as_str() {
            "continuous" | "ortho" => {
                let setting = match key.to_ascii_lowercase().as_str() {
                    "continuous" => &mut p.options.continuous,
                    _ => &mut p.options.ortho,
                };
                let value = if value.is_empty() {
                    Ok(!*setting)
                } else {
                    match value.to_ascii_lowercase().as_str() {
                        "yes" | "on" => Ok(true),
                        "no" | "off" => Ok(false),
                        _ => Err(Error::Invalid("Yes/No measurement option")),
                    }
                };
                Some(value.map(|v| *setting = v))
            }
            "u" | "v" if p.feature == LENGTH => Some(
                value
                    .parse::<f64>()
                    .map_err(|_| Error::Invalid("isocurve parameter"))
                    .and_then(|v| {
                        if !v.is_finite() {
                            return Err(Error::Invalid("isocurve parameter"));
                        }
                        p.options.iso = Some((key.eq_ignore_ascii_case("u"), v));
                        Ok(())
                    }),
            ),
            _ => None,
        }
    }
    pub fn measure_option_tokens(&self) -> Vec<(&'static str, &'static str)> {
        match self.measure_pending.as_ref().map(|p| p.feature) {
            Some(LENGTH) => vec![("U=", "U="), ("V=", "V="), ("Cancel", "Cancel")],
            Some(RADIUS) => vec![("Station=", "Station="), ("Cancel", "Cancel")],
            Some(_) => vec![
                ("Objects", "Objects"),
                ("Continuous", "Continuous"),
                ("Ortho", "Ortho"),
                ("Cancel", "Cancel"),
            ],
            None => vec![],
        }
    }
    pub fn measure_preview(&self, point: Point3) -> Result<Option<(String, Vec<[Point3; 2]>)>> {
        let Some(p) = &self.measure_pending else {
            return Ok(None);
        };
        if p.feature == RADIUS {
            return Ok(Some((
                self.curvature_at_pick(point)?.label().into(),
                vec![],
            )));
        }
        let mut points = p.points.clone();
        points.push(constrain_point(p, point)?);
        if points.len() != points_needed(p.feature) {
            return Ok(None);
        }
        let m = measure_points(p.feature, &points)?;
        let wire = points
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| [p[0], p[1]])
            .collect();
        Ok(Some((m.label().into(), wire)))
    }
    pub fn measure_selected_objects(&self, feature: &str) -> Result<Measurement> {
        let ids = self.selected_ordered();
        if ids.len() != 2 {
            return Err(Error::Invalid(
                "object measurement needs exactly two objects",
            ));
        }
        let a = &self.document().entities[&ids[0]];
        let b = &self.document().entities[&ids[1]];
        for e in [a, b] {
            if matches!(e.geometry, Geometry::Surface(_))
                && e.extensions
                    .contains_key(lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT)
            {
                return Err(Error::Unsupported(
                    "object measurement on a trimmed NURBS surface requires canonical trimmed BRep",
                ));
            }
        }
        if feature == ANGLE {
            let curves = selected_curves(self.document(), &ids)?;
            let endpoints = curves
                .iter()
                .map(|c| match c {
                    Curve::Line { start, end, .. } => Ok([*start, *end]),
                    _ => Err(Error::Unsupported(
                        "object angle needs two straight lines; choose point mode for other angles",
                    )),
                })
                .collect::<Result<Vec<_>>>()?;
            return measure_points(
                ANGLE,
                &[
                    endpoints[0][0],
                    endpoints[0][1],
                    endpoints[1][0],
                    endpoints[1][1],
                ],
            );
        }
        #[cfg(feature = "occt-brep")]
        {
            let limits = *self.coordinator.limits();
            let needs_native = [a, b].iter().any(|entity| matches!(entity.geometry, Geometry::NativeBrep(_)));
            let held = if needs_native { self.scene_cache_usage()? } else { Default::default() };
            let physical = || lamynus_native_owner::physical_memory().map(|sample| (sample.total_bytes, sample.available_bytes));
            let mut reservation = if needs_native {
                Some(self.coordinator.reserve_external_memory_with_held(
                    lamynus_core::budget::memory::MemoryClass::Kernel, 1, physical(), held)?)
            } else { None };
            // The source strings drop before their reservation on every error.
            let mut converted: [Option<String>; 2] = [None, None];
            let mut retained = 0u64;
            for (index, entity) in [a, b].into_iter().enumerate() {
                let Geometry::NativeBrep(native) = &entity.geometry else { continue; };
                let tolerance = self.document().effective_tolerance()?.absolute_mm;
                let remaining = limits.remaining_after(lamynus_core::budget::Usage { bytes: retained, ..Default::default() })?;
                let source = lamynus_kernel::brep::from_3dm_source_typed_admitted(&native.payload, tolerance, &remaining, |live, pending| {
                    let live = retained.checked_add(live).ok_or(Error::Overflow("native distance source"))?;
                    let needed = live.checked_add(pending).ok_or(Error::Overflow("native distance source"))?.max(1);
                    let reservation = reservation.as_mut().expect("native distance reservation");
                    if needed > reservation.bytes() {
                        self.coordinator.grow_external_memory_with_held(reservation, needed - reservation.bytes(), physical(), held)?;
                    }
                    reservation.set_allocated_bytes(live)?;
                    reservation.recheck_pending()
                })?;
                retained = retained.checked_add(source.capacity() as u64).ok_or(Error::Overflow("native distance source"))?;
                reservation.as_mut().expect("native distance reservation").set_allocated_bytes(retained)?;
                converted[index] = Some(source);
            }
            let remaining = limits.remaining_after(lamynus_core::budget::Usage { bytes: retained, ..Default::default() })?;
            let d = lamynus_kernel::measurement::distance_with_native_sources(
                &a.geometry, a.placement, converted[0].as_deref(),
                &b.geometry, b.placement, converted[1].as_deref(), &remaining,
            )
            .map_err(|e| Error::Io(e.to_string()))?;
            drop(converted);
            drop(reservation);
            Ok(Measurement::new(
                DISTANCE,
                "Minimum object distance",
                d.millimetres,
                MeasureUnit::Millimetre,
            ))
        }
        #[cfg(not(feature = "occt-brep"))]
        {
            let _ = (a, b);
            Err(Error::Unsupported("object distance requires OCCT adapter"))
        }
    }
    pub fn measure_isocurve(&self, along_u: bool, value: f64) -> Result<Measurement> {
        let ids = self.selected_ordered();
        if ids.len() != 1 {
            return Err(Error::Invalid("one surface selection"));
        }
        let e = &self.document().entities[&ids[0]];
        if e.extensions
            .contains_key(lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT)
        {
            return Err(Error::Unsupported(
                "trimmed surface isocurve measurement requires canonical trimmed BRep",
            ));
        }
        let Geometry::Surface(s) = &e.geometry else {
            return Err(Error::Invalid("surface selection"));
        };
        let iso = if along_u {
            lamynus_core::surface_kernel::SurfaceIso::U
        } else {
            lamynus_core::surface_kernel::SurfaceIso::V
        };
        let c = Curve::Nurbs(lamynus_core::surface_kernel::isocurve(
            s,
            iso,
            value,
            self.coordinator.limits(),
        )?);
        let c = lamynus_core::top11::bake_curve(&c, e.placement)?;
        let length = curve_ops::arc_length(&c, self.coordinator.limits())?;
        if !length.is_finite() {
            return Err(Error::Invalid("measured isocurve length"));
        }
        Ok(Measurement::new(
            LENGTH,
            if along_u {
                "U isocurve length"
            } else {
                "V isocurve length"
            },
            length,
            MeasureUnit::Millimetre,
        ))
    }
    pub(super) fn selected_length(&self, ids: &[ObjectId]) -> Result<Measurement> {
        if ids.is_empty() {
            return Err(Error::Missing("length selection"));
        }
        let mut total = 0.;
        for id in ids {
            let e = &self.document().entities[id];
            if e.extensions.contains_key(lamynus_core::annotation::SLOT) {
                return Err(Error::Invalid(
                    "Length expects model curves/edges, not annotation strokes",
                ));
            }
            match &e.geometry {
                Geometry::Curve(c) => {
                    total += curve_ops::arc_length(
                        &lamynus_core::top11::bake_curve(c, e.placement)?,
                        self.coordinator.limits(),
                    )?
                }
                #[cfg(feature = "occt-brep")]
                Geometry::Brep(b) => {
                    let selected = self
                        .subselection
                        .iter()
                        .filter(|s| s.root == *id)
                        .collect::<Vec<_>>();
                    if selected.is_empty() {
                        total += lamynus_kernel::measurement::edge_length(
                            b,
                            None,
                            e.placement,
                            self.coordinator.limits(),
                        )
                        .map_err(|e| Error::Io(e.to_string()))?;
                    } else {
                        for s in selected {
                            self.document().resolve(&s.source)?;
                            if !s.path.is_empty() {
                                return Err(Error::Unsupported("instance member edge measurement"));
                            }
                            let lamynus_scene::scene::Subelement::BrepEdge(edge) = s.subset else {
                                return Err(Error::Invalid(
                                    "Length sub-selection requires BRep edges",
                                ));
                            };
                            let scene = self.scene.as_ref().ok_or(Error::Missing("Length scene"))?;
                            s.validate(scene, self.coordinator.epoch())?;
                            let display = scene.root_brep_pick_display(&s.source)?;
                            let index = display.topology.edges.iter().position(|id| *id == edge)
                                .ok_or(Error::Stale("BRep edge"))?;
                            let tolerance = self.document().tolerance().map_or(1e-6, |value| value.absolute_mm.min(1e-6));
                            let pick_tolerance = display.deflection_mm + tolerance;
                            total += lamynus_kernel::measurement::verified_display_edge_length(
                                b, e.placement, &display.points, &display.segments,
                                u32::try_from(index).map_err(|_| Error::Overflow("Length display edge"))?,
                                pick_tolerance, tolerance, self.coordinator.limits(),
                            )
                            .map_err(|e| Error::Io(e.to_string()))?;
                        }
                    }
                }
                _ => {
                    return Err(Error::Unsupported(
                        "Length expects curves, canonical BRep edges, or a surface isocurve",
                    ));
                }
            }
        }
        if !total.is_finite() {
            return Err(Error::Invalid("total measured length"));
        }
        Ok(Measurement::new(
            LENGTH,
            "Length",
            total,
            MeasureUnit::Millimetre,
        ))
    }
    pub fn measure_selected_integral(&self, feature: &str) -> Result<Measurement> {
        let ids = self.selected_ordered();
        if ids.is_empty() {
            return Err(Error::Missing("area/volume selection"));
        }
        let mut total = 0.;
        for id in ids {
            let e = &self.document().entities[&id];
            if matches!(e.geometry, Geometry::Surface(_))
                && e.extensions
                    .contains_key(lamynus_core::model::TRIM_SURFACE_EXTENSION_SLOT)
            {
                return Err(Error::Unsupported(
                    "area of trimmed NURBS surfaces requires canonical trimmed BRep",
                ));
            }
            match &e.geometry {
                Geometry::Surface(s) if feature == AREA => {
                    let mut s = s.clone();
                    for p in &mut s.poles {
                        *p = e.placement.point(*p)?;
                    }
                    total += lamynus_core::measure_geometry::surface_area(
                        &s,
                        1e-7,
                        self.coordinator.limits(),
                    )?;
                }
                #[cfg(feature = "occt-brep")]
                Geometry::Brep(b) => {
                    let b = if e.placement == Transform::identity() {
                        self.coordinator.materialize_brep_with_held(b, self.scene_cache_usage()?)?
                    } else {
                        lamynus_kernel::transform_ops::transform_brep(
                            b,
                            &e.placement,
                            0.1,
                            self.coordinator.limits(),
                        )
                        .map_err(|e| Error::Io(e.to_string()))?
                    };
                    let m = lamynus_kernel::creation::measure(&b, self.coordinator.limits())
                        .map_err(|e| Error::Io(e.to_string()))?;
                    if feature == VOLUME && (!m.closed || m.solids == 0) {
                        return Err(Error::Invalid("volume requires a closed solid"));
                    }
                    total += if feature == AREA {
                        m.area_mm2
                    } else {
                        m.volume_mm3.abs()
                    };
                }
                _ => {
                    return Err(Error::Unsupported(
                        "area/volume needs canonical BRep; area also supports NURBS surfaces",
                    ));
                }
            }
        }
        if !total.is_finite() {
            return Err(Error::Invalid("total measured area/volume"));
        }
        Ok(Measurement::new(
            if feature == AREA { AREA } else { VOLUME },
            if feature == AREA { "Area" } else { "Volume" },
            total,
            if feature == AREA {
                MeasureUnit::SquareMillimetre
            } else {
                MeasureUnit::CubicMillimetre
            },
        ))
    }
}
