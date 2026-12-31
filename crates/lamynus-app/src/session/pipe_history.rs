// SPDX-License-Identifier: LGPL-2.1-or-later
//! Whole-curve Pipe. Each output owns one source binding even in a Multiple batch.
pub(crate) const COMMAND: &str = "Pipe";

#[cfg(feature = "occt-brep")]
pub(super) use native::*;

#[cfg(feature = "occt-brep")]
mod native {
    use super::super::{Controller, solid::label};
    use super::COMMAND;
    use lamynus_core::{
        Error, Result,
        associative::{RebuildRequest, RebuiltOutput},
        brep::{Brep, BrepSourceAccess},
        budget::{Limits, Usage, memory::MemoryClass},
        geometry::{Geometry, Transform, Unit},
        history::{Recipe, ReplayEnvironment, Tolerance},
        identity::ObjectId,
        model::Entity,
        producers::{FeatureProducer, ProducerRegistry},
        request::{Options, Selection, SourceBinding, Value},
        transaction::{Cancellation, ExternalMemoryReservation, Mutation, TransactionCoordinator},
        units::LengthMm,
    };
    use lamynus_kernel::brep::TopologyAttestation;
    use std::{cell::RefCell, rc::Rc};

    pub(in crate::session) struct PipeBuild<'a> {
        pub(in crate::session) limits: &'a Limits,
        coordinator: Option<&'a TransactionCoordinator>,
        cancel: Option<&'a Cancellation>,
    }
    impl<'a> PipeBuild<'a> {
        pub(in crate::session) fn interactive(c: &'a Controller) -> Self {
            Self {
                limits: c.coordinator.limits(),
                coordinator: Some(&c.coordinator),
                cancel: None,
            }
        }
        pub(in crate::session) fn admit(&self, held: Usage) -> Result<()> {
            if self.cancel.is_some_and(Cancellation::is_canceled) {
                return Err(Error::Canceled);
            }
            if let Some(c) = self.coordinator {
                c.retained_usage_with_held_usage(held)?;
            } else {
                self.limits.remaining_after(held)?;
            }
            Ok(())
        }
    }

    const RADII: [&str; 4] = ["radius_mm", "end_mm", "second_start_mm", "second_end_mm"];
    #[derive(Clone, Copy)]
    pub(in crate::session) struct Profile<'a> {
        pub(in crate::session) radii: &'a [f64],
        pub(in crate::session) capped: bool,
        pub(in crate::session) round: bool,
        pub(in crate::session) local: bool,
        // Intermediate (normalized rail parameter, radius in mm) pairs only.
        pub(in crate::session) stations: &'a [(f64, f64)],
    }

    impl Profile<'_> {
        pub(in crate::session) fn build(
            self,
            build: &PipeBuild<'_>,
            axis: &Entity,
            held: Usage,
        ) -> Result<Brep> {
            let Self {
                radii,
                capped,
                round,
                local,
                stations,
            } = self;
            if !stations.is_empty() {
                let [start, end] = radii else {
                    return Err(Error::Invalid("Pipe station endpoints"));
                };
                let mut points = Vec::new();
                points
                    .try_reserve_exact(stations.len() + 2)
                    .map_err(|_| Error::Budget("Pipe stations"))?;
                points.push((0., *start));
                points.extend_from_slice(stations);
                points.push((1., *end));
                points.sort_by(|a, b| a.0.total_cmp(&b.0));
                if points.windows(2).any(|p| p[0].0 >= p[1].0)
                    || points[0].0 != 0.
                    || points.last().unwrap().0 != 1.
                {
                    return Err(Error::Invalid("Pipe station order"));
                }
                if !local
                    && !round
                    && let Geometry::Curve(lamynus_core::geometry::Curve::Line { start, end, .. }) =
                        &axis.geometry
                {
                    return lamynus_kernel::creation::pipe_stations_straight(
                        [axis.placement.point(*start)?, axis.placement.point(*end)?],
                        &points,
                        capped,
                        lamynus_kernel::creation::DEFAULT_DEFLECTION_MM,
                        build.limits,
                    )
                    .map_err(|e| Error::Io(format!("Pipe stations: {e}")));
                }
                return build
                    .solid_pipe_curve_station_shape(axis, &points, capped, local, round, held);
            }
            if local {
                if !matches!(radii.len(), 2 | 4) {
                    return Err(Error::Invalid("Pipe Local radii"));
                }
                return build.local(axis, radii, capped, round, held);
            }
            build.shape(axis, radii, capped, round, held)
        }
        fn parameters(self) -> Result<Options> {
            let Self {
                radii,
                capped,
                round,
                local,
                stations,
            } = self;
            if !matches!(radii.len(), 1 | 2 | 4) {
                return Err(Error::Invalid("Pipe radius count"));
            }
            let mut params = Options::new();
            for (key, r) in RADII.iter().zip(radii) {
                params.insert((*key).into(), Value::length(LengthMm::try_new(*r)?));
            }
            let cap = if round {
                "Round"
            } else if capped {
                "Flat"
            } else {
                "None"
            };
            params.insert("cap".into(), Value::Choice(cap.into()));
            if local {
                params.insert("local".into(), Value::Boolean(true));
            }
            for (index, &(position, radius)) in stations.iter().enumerate() {
                params.insert(format!("station_{index}"), Value::ratio(position)?);
                params.insert(
                    format!("station_radius_{index}"),
                    Value::length(LengthMm::try_new(radius)?),
                );
            }
            Ok(params)
        }
    }
    impl Controller {
        fn pipe_axis(&self, id: ObjectId) -> Result<SourceBinding> {
            Ok(SourceBinding {
                role: "axis".into(),
                source: self.document().stamp(id)?,
                selection: Selection::Whole,
            })
        }

        pub(in crate::session) fn create_linked_pipe(
            &mut self,
            feature: &'static str,
            id: ObjectId,
            radii: &[f64],
            capped: bool,
            round: bool,
        ) -> Result<()> {
            self.create_profile_pipe(
                feature,
                id,
                Profile {
                    radii,
                    capped,
                    round,
                    local: false,
                    stations: &[],
                },
            )
        }
        pub(in crate::session) fn create_profile_pipe(
            &mut self,
            feature: &'static str,
            id: ObjectId,
            profile: Profile<'_>,
        ) -> Result<()> {
            let axis = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Stale("Pipe curve"))?;
            let body = profile.build(
                &PipeBuild::interactive(self),
                axis,
                self.scene_cache_usage()?,
            )?;
            if !self.history_record {
                return self.insert_solid(feature, label(feature), body);
            }
            let inputs = vec![self.pipe_axis(id)?];
            let params = profile.parameters()?;
            let (source, mut guard, proof, storage) = self.reserve_attested_brep_candidate(body)?;
            let entity = Entity::new(
                label(feature),
                Geometry::Brep(source),
                self.document().current_layer,
            );
            let output = entity.id;
            if let Err(err) = self.commit_entity_with_history_inner(
                feature,
                label(feature),
                entity,
                COMMAND,
                inputs,
                Some(&mut guard),
                params,
                true,
            ) {
                self.coordinator.prune_orphaned_brep_representations();
                return Err(err);
            }
            self.retain_pipe_proof(output, proof, storage);
            Ok(())
        }

        pub(in crate::session) fn pipe_history_mutation(
            &self,
            id: ObjectId,
            output: ObjectId,
            profile: Profile<'_>,
        ) -> Result<Mutation> {
            let mut recipe = Recipe::new(
                self.document,
                COMMAND,
                vec![self.pipe_axis(id)?],
                vec![output],
                ReplayEnvironment {
                    command_version: 1,
                    solver: "lamynus-app".into(),
                    solver_version: env!("CARGO_PKG_VERSION").into(),
                    schema_version: 1,
                    length_unit: Unit::Millimeter,
                    frame: Transform::identity(),
                    tolerance: self
                        .document()
                        .tolerance()
                        .cloned()
                        .unwrap_or_else(Tolerance::lamynus_template),
                },
            );
            recipe.parameters = profile.parameters()?;
            recipe.policy.update = self.history_update;
            Ok(Mutation::History {
                document: self.document,
                expected_revision: self.document().revision,
                recipe: Box::new(recipe),
                published: vec![],
            })
        }

        fn retain_pipe_proof(
            &mut self,
            id: ObjectId,
            proof: TopologyAttestation,
            storage: ExternalMemoryReservation,
        ) {
            if let Err(e) = self.retain_published_brep_proof(id, proof, storage) {
                self.events.emit(
                    crate::command_events::EventKind::Warn,
                    COMMAND,
                    &format!("Could not retain Pipe save evidence: {e}"),
                    None,
                );
            }
        }
    }

    // Keep native face/edge identities with the exact BRep returned to the transaction.
    // Only the winning worker transfers these proofs into the document's save cache.
    #[derive(Default)]
    pub(in crate::session) struct Proofs(
        Vec<(ObjectId, TopologyAttestation, ExternalMemoryReservation)>,
    );
    impl Proofs {
        pub(in crate::session) fn publish(self, c: &mut Controller) {
            for (id, proof, storage) in self.0 {
                c.retain_pipe_proof(id, proof, storage);
            }
        }
    }
    #[derive(Clone)]
    pub(in crate::session) struct Replay {
        angular: f64,
        pending: Rc<RefCell<Vec<(ObjectId, TopologyAttestation)>>>,
    }
    impl Replay {
        pub(in crate::session) fn register(
            registry: &mut ProducerRegistry,
            angular: f64,
        ) -> Result<Self> {
            let replay = Self {
                angular,
                pending: Default::default(),
            };
            registry.register(COMMAND, replay.clone())?;
            // Both native producers publish through the same topology proof owner.
            registry.register("Sweep4", replay.clone())?;
            Ok(replay)
        }
        pub(in crate::session) fn reserve(
            self,
            c: &TransactionCoordinator,
            held: Usage,
        ) -> Result<Proofs> {
            let mut proofs = Proofs::default();
            for (id, proof) in self.pending.borrow_mut().drain(..) {
                let bytes = proof.storage_bytes()?;
                let physical =
                    lamynus_native_owner::physical_memory().map(|s| (s.total_bytes, s.available_bytes));
                let storage = c.reserve_external_memory_with_allocated(
                    MemoryClass::CpuCache,
                    bytes,
                    bytes,
                    physical,
                    held,
                )?;
                proofs.0.push((id, proof, storage));
            }
            Ok(proofs)
        }
    }
    impl FeatureProducer for Replay {
        fn produce(&self, req: &RebuildRequest) -> Result<Vec<RebuiltOutput>> {
            self.produce_with_candidates(req).map(|r| r.0)
        }
        fn produce_with_candidates(
            &self,
            req: &RebuildRequest,
        ) -> Result<(Vec<RebuiltOutput>, Vec<Brep>)> {
            self.produce_limited_with_candidates(req, &Limits::default(), &Cancellation::default())
        }
        fn produce_limited_with_candidates(
            &self,
            req: &RebuildRequest,
            limits: &Limits,
            cancel: &Cancellation,
        ) -> Result<(Vec<RebuiltOutput>, Vec<Brep>)> {
            let [out] = req.outputs.as_slice() else {
                return Err(Error::Invalid("native history output"));
            };
            let build = PipeBuild { limits, coordinator: None, cancel: Some(cancel) };
            build.admit(Usage::default())?;
            let shape = if req.command == "Sweep4" {
                let mut curves = Vec::with_capacity(req.inputs.len());
                for (index, input) in req.inputs.iter().enumerate() {
                    let expected = if index < 4 { "rail" } else { "profile" };
                    if input.role != expected || input.object != input.entity.id || input.object == *out {
                        return Err(Error::Invalid("Sweep 4 history input"));
                    }
                    let Geometry::Curve(curve) = &input.entity.geometry else {
                        return Err(Error::Invalid("Sweep 4 history curve"));
                    };
                    curves.push(lamynus_core::top11::bake_curve(curve, input.entity.placement)?);
                }
                Controller::sweep4_from_curves(&curves, limits)?
            } else {
                pipe_from_inputs(req, &build)?
            };
            let held = shape.storage_usage(limits)?;
            build.admit(held)?;
            let snapshot = lamynus_kernel::brep::capture_source_topology(
                shape.source(),
                shape.display().deflection_mm,
                self.angular,
                limits,
                |live, pending| {
                    let mut total = held;
                    total.add(
                        Usage {
                            bytes: live.checked_add(pending).ok_or(Error::Overflow("history topology"))?,
                            ..Usage::default()
                        },
                        limits,
                    )?;
                    build.admit(total)
                },
            )
            .map_err(|e| Error::Io(format!("{} topology: {e}", req.command)))?;
            let (body, proof) = snapshot.into_parts();
            let geometry = Geometry::Brep(body.to_canonical());
            geometry.validate(limits)?;
            build.admit(Usage::default())?;
            self.pending.borrow_mut().push((*out, proof));
            Ok((
                vec![RebuiltOutput {
                    object: *out,
                    geometry,
                    placement: None,
                    pave_frame: None,
                    gem_record: None,
                }],
                vec![body],
            ))
        }
    }

    fn pipe_from_inputs(req: &RebuildRequest, build: &PipeBuild<'_>) -> Result<Brep> {
        let limits = build.limits;
        let ([axis], [out]) = (req.inputs.as_slice(), req.outputs.as_slice()) else {
            return Err(Error::Invalid("Pipe history bindings"));
        };
        if axis.role != "axis"
            || axis.object != axis.entity.id
            || axis.object == *out
            || !matches!(axis.entity.geometry, Geometry::Curve(_))
        {
            return Err(Error::Invalid("Pipe history axis"));
        }
        let (capped, round) = match req.parameters.get("cap") {
            Some(Value::Choice(s)) => match s.as_str() {
                "Round" => (true, true),
                "Flat" => (true, false),
                "None" => (false, false),
                _ => return Err(Error::Invalid("Pipe cap")),
            },
            _ => return Err(Error::Missing("Pipe cap")),
        };
        let mut radii = Vec::new();
        for key in RADII {
            let Some(value) = req.parameters.get(key) else {
                break;
            };
            let r = value
                .as_length()
                .map_err(|_| Error::Invalid("Pipe radius unit"))?
                .mm();
            if !r.is_finite() || r <= 0. {
                return Err(Error::Invalid("Pipe radius"));
            }
            radii.push(r);
        }
        let local = match req.parameters.get("local") {
            Some(Value::Boolean(value)) => *value,
            None => false,
            _ => return Err(Error::Invalid("Pipe shape blending")),
        };
        let base = 1 + radii.len() + usize::from(req.parameters.contains_key("local"));
        let extra = req.parameters.len() - base;
        if !matches!(radii.len(), 1 | 2 | 4)
            || extra % 2 != 0
            || (extra / 2) as u64 > limits.max_points
        {
            return Err(Error::Invalid("Pipe history radii"));
        }
        let mut stations = Vec::new();
        stations
            .try_reserve_exact(extra / 2)
            .map_err(|_| Error::Budget("Pipe stations"))?;
        for i in 0..extra / 2 {
            let pos = req
                .parameters
                .get(&format!("station_{i}"))
                .ok_or(Error::Missing("Pipe station"))?
                .as_ratio()
                .map_err(|_| Error::Invalid("Pipe station parameter"))?;
            let r = req
                .parameters
                .get(&format!("station_radius_{i}"))
                .ok_or(Error::Missing("Pipe station radius"))?
                .as_length()
                .map_err(|_| Error::Invalid("Pipe station length"))?
                .mm();
            if !pos.is_finite() || !r.is_finite() || r <= 0. {
                return Err(Error::Invalid("Pipe station"));
            }
            stations.push((pos, r));
        }
        Profile {
            radii: &radii,
            capped,
            round,
            local,
            stations: &stations,
        }
        .build(build, &axis.entity, Usage::default())
    }
}
