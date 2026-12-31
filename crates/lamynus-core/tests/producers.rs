// SPDX-License-Identifier: LGPL-2.1-or-later
//! Real producer chain for `LAMYNUS-L2-01-04`: ring rail -> profile -> sweep.
//!
//! These tests prove the history rebuild with geometry, not only graph state: the rail is a
//! real circle, the profile is a real closed rectangle on the rail frame, the sweep is a real
//! analytic swept surface, and the registry re-runs the chain after a parameter edit.
use lamynus_core::{
    Error, Result,
    associative::{
        FeaturePort, PublishedSubshapes, RecomputeCache, RecomputeOutcome, ReferenceAnchor,
        SubshapeKind, SubshapeSignature, bind_reference, recompute_feature,
        resolve_semantic_reference,
    },
    budget::Limits,
    geometry::{Curve, Geometry, GeometryKind, Transform, Unit},
    history::{HistoryGraph, Recipe, ReplayEnvironment, Tolerance},
    identity::{HistoryId, ObjectId},
    model::{Document, Entity},
    producers::{
        ProducerRegistry, SnapshotTopology, SurfaceSweepBackend, SweepBackend, TopologyProvider,
        recompute_registered, reference_registry,
    },
    request::{Selection, SourceBinding, Value},
};

fn limits() -> Limits {
    Limits::default()
}

#[test]
fn existing_profile_moves_to_rail_without_replacing_its_shape() {
    let profile = lamynus_core::curve_build::polyline(&[
        [10., 20., 30.], [12., 20., 30.], [10., 21., 30.], [10., 20., 30.],
    ]).unwrap();
    let rail = Curve::Line { start: [0., 0., 0.], end: [0., 10., 0.], domain: [0., 1.] };
    let placed = lamynus_core::producers::place_profile_curve_on_rail(
        &profile, Transform::translation([10., 20., 30.]), &rail, 0.5, 0., &limits()).unwrap();
    let expected = lamynus_core::curve_build::polyline(&[
        [0., 5., 0.], [2., 5., 0.], [0., 5., -1.], [0., 5., 0.],
    ]).unwrap();
    assert_eq!(placed, expected);
    assert!(lamynus_core::producers::place_profile_curve_on_rail(
        &profile, Transform::identity(), &rail, 1.1, 0., &limits()).is_err());
    assert!(lamynus_core::producers::place_profile_curve_on_rail(
        &profile, Transform::scale([2., 1., 1.]).unwrap(), &rail, 0.5, 0., &limits()).is_err());
}

#[test]
fn rail_profile_producer_uses_the_linked_source_shape() {
    use lamynus_core::{associative::{InputSnapshot, RebuildRequest}, producers::{FeatureProducer, RailProfileProducer},
        units::AngleDeg};
    let profile = lamynus_core::curve_build::polyline(&[
        [0., 0., 0.], [2., 0., 0.], [0., 1., 0.], [0., 0., 0.],
    ]).unwrap();
    let source = Entity::new("source profile", Geometry::Curve(profile), None);
    let rail = Entity::new("rail", curve([0., 0., 0.], [0., 10., 0.]), None);
    let document = Document::with_template_tolerance("linked profile");
    let mut request = RebuildRequest {
        recipe: HistoryId::new(), command: "RailProfile".into(), document: document.id,
        parameters: [("width_mm".into(), length(4.)), ("height_mm".into(), length(1.)),
            ("position".into(), Value::ratio(0.5).unwrap()),
            ("roll_deg".into(), Value::angle(AngleDeg::try_new(0.).unwrap()))].into_iter().collect(),
        inputs: vec![InputSnapshot { role: "rail".into(), object: rail.id, entity: rail },
            InputSnapshot { role: "source_profile".into(), object: source.id, entity: source }],
        outputs: vec![ObjectId::new()], output_snapshot: None,
    };
    let result = RailProfileProducer.produce(&request).unwrap();
    let expected = lamynus_core::curve_build::polyline(&[
        [0., 5., 0.], [4., 5., 0.], [0., 5., -1.], [0., 5., 0.],
    ]).unwrap();
    assert_eq!(result[0].geometry, Geometry::Curve(expected));
    request.inputs[1].entity.geometry = curve([0., 0., 0.], [1., 0., 0.]);
    assert!(RailProfileProducer.produce(&request).is_err());
}

fn environment() -> ReplayEnvironment {
    ReplayEnvironment {
        command_version: 1,
        solver: "lamynus".into(),
        solver_version: "1".into(),
        schema_version: 1,
        length_unit: Unit::Millimeter,
        frame: Transform::identity(),
        tolerance: Tolerance::try_new(0.001, 1.0e-4, 1.0e-9).unwrap(),
    }
}

fn curve(start: [f64; 3], end: [f64; 3]) -> Geometry {
    Geometry::Curve(Curve::Line {
        start,
        end,
        domain: [0.0, 1.0],
    })
}

fn add(document: &mut Document, label: &str, geometry: Geometry) -> ObjectId {
    let entity = Entity::new(label, geometry, None);
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn binding(document: &Document, id: ObjectId, role: &str) -> SourceBinding {
    SourceBinding {
        role: role.into(),
        source: document.stamp(id).unwrap(),
        selection: Selection::Whole,
    }
}

fn length(value: f64) -> Value {
    Value::length(lamynus_core::units::LengthMm::try_new(value).unwrap())
}

fn curve_port(role: &str) -> FeaturePort {
    FeaturePort::geometry(role, &[GeometryKind::Curve])
}

fn typed_feature(
    document: &Document,
    command: &str,
    inputs: Vec<(SourceBinding, FeaturePort)>,
    outputs: Vec<ObjectId>,
) -> Recipe {
    let input_ports = inputs.iter().map(|(_, port)| port.clone()).collect();
    let output_ports = outputs
        .iter()
        .map(|id| FeaturePort::geometry("result", &[document.entities[id].geometry.kind()]))
        .collect();
    Recipe::new(
        document.id,
        command,
        inputs.into_iter().map(|(binding, _)| binding).collect(),
        outputs,
        environment(),
    )
    .with_ports(input_ports, output_ports)
}

struct Chain {
    document: Document,
    rail: HistoryId,
    profile: HistoryId,
    sweep: HistoryId,
    out_rail: ObjectId,
    out_profile: ObjectId,
    out_sweep: ObjectId,
}

fn chain(width_mm: f64) -> Chain {
    let mut document = Document::new("ring-chain");
    // Placeholder geometry of the right kind; the first recompute replaces all three with
    // real producer output.
    let rail_curve = Curve::Circle {
        center: [0.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        radius: 9.0,
        domain: [0.0, std::f64::consts::TAU],
        angle_domain: None,
    };
    let profile_curve = Curve::Circle {
        center: [9.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 0.0, 1.0],
        radius: 1.0,
        domain: [0.0, std::f64::consts::TAU],
        angle_domain: None,
    };
    let sweep_surface = SurfaceSweepBackend
        .sweep(&rail_curve, &profile_curve, false, &limits())
        .unwrap();
    let out_rail = add(&mut document, "Rail", Geometry::Curve(rail_curve));
    let out_profile = add(&mut document, "Profile", Geometry::Curve(profile_curve));
    let out_sweep = add(&mut document, "Sweep", sweep_surface);
    let mut rail = typed_feature(&document, "RingRail", vec![], vec![out_rail]);
    rail.parameters.insert("diameter_mm".into(), length(18.0));
    let mut profile = typed_feature(
        &document,
        "RailProfile",
        vec![(binding(&document, out_rail, "rail"), curve_port("rail"))],
        vec![out_profile],
    );
    profile
        .parameters
        .insert("width_mm".into(), length(width_mm));
    profile.parameters.insert("height_mm".into(), length(1.5));
    let sweep = typed_feature(
        &document,
        "RailSweep",
        vec![
            (binding(&document, out_rail, "rail"), curve_port("rail")),
            (
                binding(&document, out_profile, "profile"),
                curve_port("profile"),
            ),
        ],
        vec![out_sweep],
    );
    let ids = (rail.id, profile.id, sweep.id);
    let mut graph = HistoryGraph::default();
    for recipe in [rail, profile, sweep] {
        graph.recipes.insert(recipe.id, recipe);
    }
    document.history = graph;
    Chain {
        document,
        rail: ids.0,
        profile: ids.1,
        sweep: ids.2,
        out_rail,
        out_profile,
        out_sweep,
    }
}

fn rebuild_chain(chain: &mut Chain, registry: &ProducerRegistry) -> Result<Vec<RecomputeOutcome>> {
    let mut cache = RecomputeCache::default();
    let mut outcomes = Vec::new();
    for id in [chain.rail, chain.profile, chain.sweep] {
        outcomes.push(recompute_registered(
            &mut chain.document,
            &mut cache,
            id,
            registry,
        )?);
    }
    Ok(outcomes)
}

fn face_signature(outcome: &RecomputeOutcome, output: ObjectId) -> SubshapeSignature {
    let RecomputeOutcome::Rebuilt { subshapes, .. } = outcome else {
        panic!("expected a rebuild, got {outcome:?}");
    };
    subshapes
        .iter()
        .find(|set| set.output == output)
        .expect("output subshapes")
        .subshapes
        .iter()
        .find(|subshape| subshape.name == "face:0")
        .expect("face:0")
        .signature
}

#[test]
fn join_history_rebuilds_from_parents_and_retains_last_good_result_on_failure() {
    let mut document = Document::new("join-history");
    let a = add(&mut document, "a", curve([0.0; 3], [1.0, 0.0, 0.0]));
    let b = add(&mut document, "b", curve([0.0; 3], [1.0, 0.0, 0.0]));
    document.entities.get_mut(&b).unwrap().placement = Transform::translation([1.0, 0.0, 0.0]);
    let child = add(&mut document, "child", curve([0.0; 3], [2.0, 0.0, 0.0]));
    let mut recipe = Recipe::new(
        document.id,
        "JoinHistory",
        vec![binding(&document, a, "curve"), binding(&document, b, "curve")],
        vec![child],
        environment(),
    );
    recipe.parameters.insert("tolerance_mm".into(), length(0.001));
    let id = recipe.id;
    document.history.recipes.insert(id, recipe);
    let registry = reference_registry().unwrap();
    let mut cache = RecomputeCache::default();
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(), RecomputeOutcome::Rebuilt { .. }));
    assert!(document.entities.contains_key(&a) && document.entities.contains_key(&b));
    let before = document.entities[&child].geometry.clone();
    document.entities.get_mut(&b).unwrap().geometry = curve([0.0; 3], [2.0, 0.0, 0.0]);
    document.entities.get_mut(&b).unwrap().geometry_revision += 1;
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(), RecomputeOutcome::Rebuilt { .. }));
    let updated = document.entities[&child].geometry.clone();
    assert_ne!(before, updated);
    assert_eq!(document.results[&child].source_stamps, vec![document.stamp(a).unwrap(), document.stamp(b).unwrap()]);
    let Geometry::Curve(joined) = &updated else { panic!("joined curve") };
    let ends = lamynus_core::curve_ops::curve_endpoints(joined, &limits()).unwrap();
    assert!(ends.contains(&[0.0, 0.0, 0.0]) && ends.contains(&[3.0, 0.0, 0.0]));
    document.entities.get_mut(&b).unwrap().geometry = curve([10.0, 0.0, 0.0], [11.0, 0.0, 0.0]);
    document.entities.get_mut(&b).unwrap().geometry_revision += 1;
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(), RecomputeOutcome::Failed { previous_retained: true, .. }));
    assert_eq!(document.entities[&child].geometry, updated);
    assert!(document.entities.contains_key(&a) && document.entities.contains_key(&b));
}

#[test]
fn gem_control_history_producer_keeps_geometry_and_reads_current_guide() {
    use lamynus_core::gem::{GemRecord, GemSpec};
    use lamynus_core::gem_placement::{GemControlBinding, GemControlDirection, GemControlRecipe, GemNorthAxis, GEM_CONTROL_HISTORY_COMMAND};
    let mut document = Document::new("gem control history");
    let mut gem = GemRecord::new(GemSpec::round(4., 2.48).unwrap()).entity(None).unwrap();
    let gem_id = gem.id;
    let original_geometry = gem.geometry.clone();
    let guide = Entity::new("guide", Geometry::Point([4., 1., 0.]), None);
    let guide_id = guide.id;
    gem.extensions.insert(lamynus_core::model::GEM_PAVE_FRAME_SLOT.into(), lamynus_core::gem_pave::PaveGemFrame {
        surface: guide_id, local: Transform::identity(), recorded: Transform::identity() }.to_extension().unwrap());
    document.entities.insert(gem_id, gem);
    document.entities.insert(guide_id, guide);
    let control = GemControlRecipe { culet: Some(GemControlBinding { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), north: None,
        axis: GemNorthAxis::YPositive, reference: Transform::identity() };
    let mut recipe = Recipe::new(document.id, GEM_CONTROL_HISTORY_COMMAND,
        vec![binding(&document, guide_id, "guide")], vec![gem_id], environment());
    recipe.parameters.insert("control".into(), Value::Text(serde_json::to_string(&control).unwrap()));
    let id = recipe.id;
    document.history.recipes.insert(id, recipe);
    let registry = reference_registry().unwrap();
    let mut cache = RecomputeCache::default();
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(), RecomputeOutcome::Rebuilt { .. }));
    let first = document.entities[&gem_id].placement;
    assert_eq!(document.entities[&gem_id].geometry, original_geometry);
    let frame = lamynus_core::gem_pave::PaveGemFrame::from_extension(&document.entities[&gem_id].extensions[lamynus_core::model::GEM_PAVE_FRAME_SLOT]).unwrap();
    assert_eq!(frame.recorded, first);
    document.entities.get_mut(&guide_id).unwrap().placement = Transform::translation([0., 3., 0.]);
    document.entities.get_mut(&guide_id).unwrap().geometry_revision += 1;
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(), RecomputeOutcome::Rebuilt { .. }));
    assert_ne!(document.entities[&gem_id].placement, first);
    let frame = lamynus_core::gem_pave::PaveGemFrame::from_extension(&document.entities[&gem_id].extensions[lamynus_core::model::GEM_PAVE_FRAME_SLOT]).unwrap();
    assert_eq!(frame.recorded, document.entities[&gem_id].placement);
    assert_eq!(document.entities[&gem_id].geometry, original_geometry);
    document.entities.get_mut(&guide_id).unwrap().placement = Transform::identity();
    document.entities.get_mut(&guide_id).unwrap().geometry_revision += 1;
    recompute_registered(&mut document, &mut cache, id, &registry).unwrap();
    assert_eq!(document.entities[&gem_id].placement, first);
}

#[test]
fn gem_control_setting_history_follows_gem_and_rejects_size_change() {
    use lamynus_core::{gem::{GemRecord, GemSpec}, producers::GEM_CONTROL_SETTING_HISTORY_COMMAND};
    let mut document = Document::new("controlled gem setting");
    let spec = GemSpec::round(4., 2.48).unwrap();
    let gem = GemRecord::new(spec.clone()).entity(None).unwrap();
    let gem_id = gem.id;
    document.entities.insert(gem_id, gem);
    let body = add(&mut document, "setting", curve([0.; 3], [1., 0., 0.]));
    let local = Transform::translation([1., 2., 3.]);
    let mut recipe = Recipe::new(document.id, GEM_CONTROL_SETTING_HISTORY_COMMAND,
        vec![binding(&document, gem_id, "gem")], vec![body], environment());
    recipe.parameters.insert("gem_spec".into(), Value::Text(serde_json::to_string(&spec).unwrap()));
    recipe.parameters.insert("local".into(), Value::Text(serde_json::to_string(&local).unwrap()));
    let id = recipe.id;
    document.history.recipes.insert(id, recipe);
    let registry = reference_registry().unwrap();
    let mut cache = RecomputeCache::default();
    recompute_registered(&mut document, &mut cache, id, &registry).unwrap();
    assert_eq!(document.entities[&body].placement, local);
    document.entities.get_mut(&gem_id).unwrap().placement = Transform::translation([4., 0., 0.]);
    document.entities.get_mut(&gem_id).unwrap().geometry_revision += 1;
    recompute_registered(&mut document, &mut cache, id, &registry).unwrap();
    let moved = document.entities[&body].placement;
    assert_eq!(moved, Transform::translation([5., 2., 3.]));
    let changed = GemRecord::new(GemSpec::round(5., 3.1).unwrap());
    let extension = changed.entity(None).unwrap().extensions[lamynus_core::model::GEM_EXTENSION_SLOT].clone();
    document.entities.get_mut(&gem_id).unwrap().extensions.insert(lamynus_core::model::GEM_EXTENSION_SLOT.into(), extension);
    document.entities.get_mut(&gem_id).unwrap().attributes_revision += 1;
    assert!(matches!(recompute_registered(&mut document, &mut cache, id, &registry).unwrap(),
        RecomputeOutcome::Failed { previous_retained: true, .. }));
    assert_eq!(document.entities[&body].placement, moved);
}

#[test]
fn dependent_history_packages_placement_without_double_revision() {
    use lamynus_core::{associative::{RebuildRequest, RebuiltOutput}, geometry::Transform,
        producers::{FeatureProducer, join_history_updates_from_candidate}, transaction::{Cancellation, Mutation}};
    use std::collections::BTreeSet;
    struct PlaceOnly { geometry: Geometry, change_geometry: bool }
    impl FeatureProducer for PlaceOnly {
        fn produce(&self, request: &RebuildRequest) -> Result<Vec<RebuiltOutput>> {
            Ok(vec![RebuiltOutput { object: request.outputs[0],
                geometry: if self.change_geometry { curve([0.; 3], [8., 0., 0.]) } else { self.geometry.clone() },
                placement: Some(Transform::translation([0., 3., 0.])), pave_frame: None, gem_record: None }])
        }
        fn produce_with_limits(&self, request: &RebuildRequest, _: &Limits, _: &Cancellation) -> Result<Vec<RebuiltOutput>> {
            self.produce(request)
        }
    }
    let mut document = Document::new("placement dependency");
    let source = add(&mut document, "source", curve([0.; 3], [1., 0., 0.]));
    let output = add(&mut document, "output", curve([0.; 3], [2., 0., 0.]));
    let recipe = Recipe::new(document.id, "JoinHistory", vec![binding(&document, source, "curve")], vec![output], environment());
    document.history.recipes.insert(recipe.id, recipe);
    let mut registry = ProducerRegistry::new();
    registry.register("JoinHistory", PlaceOnly { geometry: document.entities[&output].geometry.clone(), change_geometry: false }).unwrap();
    let mut candidate = document.clone();
    candidate.revision += 1;
    candidate.entities.get_mut(&source).unwrap().geometry_revision += 1;
    let updates = join_history_updates_from_candidate(&document, &mut candidate, &BTreeSet::from([source]),
        &registry, &limits(), &Cancellation::default()).unwrap();
    assert!(updates.iter().any(|mutation| matches!(mutation, Mutation::Placement { source, placement }
        if source.object == output && *placement == Transform::translation([0., 3., 0.]))));
    assert!(!updates.iter().any(|mutation| matches!(mutation, Mutation::Geometry { source, .. } if source.object == output)));
    assert_eq!(candidate.entities[&output].geometry_revision, document.entities[&output].geometry_revision + 1);

    let mut mixed = ProducerRegistry::new();
    mixed.register("JoinHistory", PlaceOnly { geometry: document.entities[&output].geometry.clone(), change_geometry: true }).unwrap();
    let mut candidate = document.clone();
    candidate.revision += 1;
    candidate.entities.get_mut(&source).unwrap().geometry_revision += 1;
    let updates = join_history_updates_from_candidate(&document, &mut candidate, &BTreeSet::from([source]),
        &mixed, &limits(), &Cancellation::default()).unwrap();
    assert!(updates.iter().any(|mutation| matches!(mutation, Mutation::GeometryPlacement { source, geometry, placement }
        if source.object == output && *geometry == curve([0.; 3], [8., 0., 0.])
            && *placement == Transform::translation([0., 3., 0.]))));
}

#[test]
fn dependent_join_chain_rebuilds_in_order_and_stops_before_publishing_a_failed_draft() {
    use std::collections::BTreeSet;
    let mut document = Document::new("dependent joins");
    let a = add(&mut document, "a", curve([0.0; 3], [1.0, 0.0, 0.0]));
    let b = add(&mut document, "b", curve([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]));
    let c = add(&mut document, "c", curve([2.0, 0.0, 0.0], [3.0, 0.0, 0.0]));
    let first = add(&mut document, "first", curve([0.0; 3], [2.0, 0.0, 0.0]));
    let second = add(&mut document, "second", curve([0.0; 3], [3.0, 0.0, 0.0]));
    let u = add(&mut document, "u", curve([0.0, 5.0, 0.0], [1.0, 5.0, 0.0]));
    let v = add(&mut document, "v", curve([1.0, 5.0, 0.0], [2.0, 5.0, 0.0]));
    let unrelated = add(&mut document, "unrelated", curve([0.0, 5.0, 0.0], [2.0, 5.0, 0.0]));
    let mut ids = Vec::new();
    for (inputs, output) in [(vec![a, b], first), (vec![first, c], second)] {
        let mut recipe = Recipe::new(document.id, "JoinHistory",
            inputs.into_iter().map(|id| binding(&document, id, "curve")).collect(),
            vec![output], environment());
        recipe.parameters.insert("tolerance_mm".into(), length(0.001));
        ids.push(recipe.id);
        document.history.recipes.insert(recipe.id, recipe);
    }
    let mut unrelated_recipe = Recipe::new(document.id, "JoinHistory",
        vec![binding(&document, u, "curve"), binding(&document, v, "curve")],
        vec![unrelated], environment());
    unrelated_recipe.parameters.insert("tolerance_mm".into(), length(0.001));
    let unrelated_id = unrelated_recipe.id;
    document.history.recipes.insert(unrelated_id, unrelated_recipe);
    let registry = reference_registry().unwrap();
    let mut cache = RecomputeCache::default();
    for id in &ids {
        recompute_registered(&mut document, &mut cache, *id, &registry).unwrap();
    }
    recompute_registered(&mut document, &mut cache, unrelated_id, &registry).unwrap();
    let mut candidate = document.clone();
    candidate.entities.get_mut(&a).unwrap().geometry = curve([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    candidate.entities.get_mut(&a).unwrap().geometry_revision += 1;
    let outcomes = lamynus_core::producers::recompute_dependents(
        &mut candidate, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &registry, &limits(), &lamynus_core::transaction::Cancellation::default(),
    ).unwrap();
    assert_eq!(outcomes.iter().map(|outcome| match outcome {
        RecomputeOutcome::Rebuilt { recipe, .. } => *recipe,
        _ => panic!("expected rebuilt dependency"),
    }).collect::<Vec<_>>(), ids);
    assert_eq!(candidate.history.recipes[&unrelated_id], document.history.recipes[&unrelated_id]);
    assert_eq!(candidate.entities[&unrelated], document.entities[&unrelated]);
    let Geometry::Curve(joined) = &candidate.entities[&second].geometry else { panic!("curve") };
    let ends = lamynus_core::curve_ops::curve_endpoints(joined, &limits()).unwrap();
    assert!(ends.contains(&[-1.0, 0.0, 0.0]) && ends.contains(&[3.0, 0.0, 0.0]));
    let mut bad = document.clone();
    bad.entities.get_mut(&a).unwrap().geometry = curve([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    bad.entities.get_mut(&a).unwrap().geometry_revision += 1;
    bad.entities.get_mut(&c).unwrap().geometry = curve([20.0, 0.0, 0.0], [21.0, 0.0, 0.0]);
    bad.entities.get_mut(&c).unwrap().geometry_revision += 1;
    let failed = lamynus_core::producers::recompute_dependents(
        &mut bad, &mut RecomputeCache::default(), &BTreeSet::from([a, c]),
        &registry, &limits(), &lamynus_core::transaction::Cancellation::default(),
    ).unwrap();
    assert!(matches!(failed.last(), Some(RecomputeOutcome::Failed { recipe, .. }) if *recipe == ids[1]));
    assert_eq!(document.entities[&second].geometry, bad.entities[&second].geometry);
    assert_ne!(document.entities[&first].geometry, bad.entities[&first].geometry);

    let mut disabled = document.clone();
    disabled.history.recipes.get_mut(&ids[0]).unwrap().policy.update = false;
    disabled.entities.get_mut(&a).unwrap().geometry = curve([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    disabled.entities.get_mut(&a).unwrap().geometry_revision += 1;
    let skipped = lamynus_core::producers::recompute_dependents(
        &mut disabled, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &registry, &limits(), &lamynus_core::transaction::Cancellation::default(),
    ).unwrap();
    assert!(skipped.is_empty());
    assert_eq!(disabled.entities[&second].geometry, document.entities[&second].geometry);

    let mut canceled_candidate = document.clone();
    let canceled = lamynus_core::transaction::Cancellation::default();
    canceled.cancel();
    assert_eq!(lamynus_core::producers::recompute_dependents(
        &mut canceled_candidate, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &registry, &limits(), &canceled,
    ), Err(Error::Canceled));
    assert_eq!(canceled_candidate, document);
    let mut budget_candidate = document.clone();
    let small = Limits { max_bytes: 1, ..limits() };
    assert!(matches!(lamynus_core::producers::recompute_dependents(
        &mut budget_candidate, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &registry, &small, &lamynus_core::transaction::Cancellation::default(),
    ), Err(Error::Budget(_))));
    assert_eq!(budget_candidate, document);

    let mut point_candidate = document.clone();
    point_candidate.entities.get_mut(&a).unwrap().geometry = curve([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    point_candidate.entities.get_mut(&a).unwrap().geometry_revision += 1;
    let small_nodes = Limits { max_nodes: 1, ..limits() };
    let refused = lamynus_core::producers::recompute_dependents(
        &mut point_candidate, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &registry, &small_nodes, &lamynus_core::transaction::Cancellation::default(),
    ).unwrap();
    assert!(matches!(refused.last(), Some(RecomputeOutcome::Failed { recipe, .. }) if *recipe == ids[0]));
    assert_eq!(point_candidate.entities[&first].geometry, document.entities[&first].geometry);

    struct Unbounded;
    impl lamynus_core::producers::FeatureProducer for Unbounded {
        fn produce(&self, _: &lamynus_core::associative::RebuildRequest) -> Result<Vec<lamynus_core::associative::RebuiltOutput>> {
            panic!("candidate path must not call an unbounded producer")
        }
    }
    let mut unbounded_registry = ProducerRegistry::new();
    unbounded_registry.register("Unbounded", Unbounded).unwrap();
    let mut unbounded = document.clone();
    unbounded.history.recipes.get_mut(&ids[0]).unwrap().command = "Unbounded".into();
    let refused = lamynus_core::producers::recompute_dependents(
        &mut unbounded, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &unbounded_registry, &limits(), &lamynus_core::transaction::Cancellation::default(),
    ).unwrap();
    assert!(matches!(refused.last(), Some(RecomputeOutcome::Failed { reason, .. }) if reason.contains("limited history producer")));

    struct CancelDuringProduce;
    impl lamynus_core::producers::FeatureProducer for CancelDuringProduce {
        fn produce(&self, _: &lamynus_core::associative::RebuildRequest) -> Result<Vec<lamynus_core::associative::RebuiltOutput>> {
            panic!("candidate path must use caller limits")
        }
        fn produce_with_limits(&self, _: &lamynus_core::associative::RebuildRequest, _: &Limits,
            cancel: &lamynus_core::transaction::Cancellation) -> Result<Vec<lamynus_core::associative::RebuiltOutput>> {
            cancel.cancel();
            Err(Error::Canceled)
        }
    }
    let mut cancel_registry = ProducerRegistry::new();
    cancel_registry.register("CancelDuringProduce", CancelDuringProduce).unwrap();
    let mut canceled_during = document.clone();
    canceled_during.history.recipes.get_mut(&ids[0]).unwrap().command = "CancelDuringProduce".into();
    let token = lamynus_core::transaction::Cancellation::default();
    assert_eq!(lamynus_core::producers::recompute_dependents(
        &mut canceled_during, &mut RecomputeCache::default(), &BTreeSet::from([a]),
        &cancel_registry, &limits(), &token,
    ), Err(Error::Canceled));
    assert_eq!(canceled_during.entities[&first].geometry, document.entities[&first].geometry);
}

#[test]
fn the_registry_builds_rail_profile_and_sweep_from_parameters() {
    let mut chain = chain(2.0);
    let registry = reference_registry().unwrap();
    assert_eq!(
        registry.commands().collect::<Vec<_>>(),
        vec![
            "AwardRing",
            "EternityBand",
            "GemControlHistory",
            "GemControlSettingFollow",
            "GemFlowCopy",
            "GemFlowSettingCopy",
            "JoinHistory",
            "OutsideRail",
            "PaveProngFollowHistory",
            "RailProfile",
            "RailSweep",
            "RaisedBand",
            "RingRail",
            "RingResizer",
            "SignetRing"
        ]
    );
    let outcomes = rebuild_chain(&mut chain, &registry).unwrap();
    assert!(matches!(outcomes[0], RecomputeOutcome::Rebuilt { .. }));
    let Geometry::Curve(Curve::Circle { radius, .. }) =
        &chain.document.entities[&chain.out_rail].geometry
    else {
        panic!("rail must be a circle");
    };
    assert_eq!(*radius, 9.0);
    assert!(matches!(
        chain.document.entities[&chain.out_profile].geometry,
        Geometry::Curve(_)
    ));
    let Geometry::Surface(_) = &chain.document.entities[&chain.out_sweep].geometry else {
        panic!("sweep must be a surface");
    };
    let RecomputeOutcome::Rebuilt { subshapes, .. } = &outcomes[2] else {
        panic!("sweep must rebuild");
    };
    let set = subshapes
        .iter()
        .find(|set| set.output == chain.out_sweep)
        .unwrap();
    assert!(
        set.subshapes
            .iter()
            .any(|subshape| subshape.name == "face:0")
    );
    assert_eq!(
        chain.document.results[&chain.out_sweep].status,
        lamynus_core::result::ResultStatus::Current
    );
}

#[test]
fn a_parameter_edit_rebuilds_the_chain_through_the_producer_registry() {
    let mut chain = chain(2.0);
    let registry = reference_registry().unwrap();
    rebuild_chain(&mut chain, &registry).unwrap();
    let before = chain.document.entities[&chain.out_sweep].geometry.clone();
    chain
        .document
        .history
        .recipes
        .get_mut(&chain.profile)
        .unwrap()
        .parameters
        .insert("width_mm".into(), length(3.0));
    // The profile is now dirty; the sweep reads the changed profile on its own rebuild.
    let mut cache = RecomputeCache::default();
    recompute_registered(&mut chain.document, &mut cache, chain.profile, &registry).unwrap();
    let outcome =
        recompute_registered(&mut chain.document, &mut cache, chain.sweep, &registry).unwrap();
    assert!(matches!(outcome, RecomputeOutcome::Rebuilt { .. }));
    assert_ne!(
        chain.document.entities[&chain.out_sweep].geometry, before,
        "the swept surface must follow the profile edit"
    );
    // A successful rebuild re-stamps its inputs, so nothing is left stale by its own run.
    let plan = lamynus_core::history_ops::plan_document_recompute(&chain.document).unwrap();
    assert!(
        !plan.contains(&chain.profile),
        "profile must not plan itself after a successful rebuild"
    );
}

#[test]
fn a_sweep_reference_survives_an_allowed_edit_and_refuses_a_tight_move() {
    let mut allowed = chain(2.0);
    let registry = reference_registry().unwrap();
    let outcomes = rebuild_chain(&mut allowed, &registry).unwrap();
    let signature = face_signature(&outcomes[2], allowed.out_sweep);
    let limits = limits();
    let allowed_reference = bind_reference(
        &mut allowed.document.history,
        &limits,
        allowed.sweep,
        allowed.out_sweep,
        "face:0",
        ReferenceAnchor {
            kind: SubshapeKind::Face,
            fingerprint: signature,
            tolerance_mm: 100.0,
        },
    )
    .unwrap();
    allowed
        .document
        .history
        .recipes
        .get_mut(&allowed.profile)
        .unwrap()
        .parameters
        .insert("width_mm".into(), length(3.0));
    let mut cache = RecomputeCache::default();
    recompute_registered(
        &mut allowed.document,
        &mut cache,
        allowed.profile,
        &registry,
    )
    .unwrap();
    let outcome =
        recompute_registered(&mut allowed.document, &mut cache, allowed.sweep, &registry).unwrap();
    let RecomputeOutcome::Rebuilt { subshapes, .. } = &outcome else {
        panic!("allowed edit must rebuild, got {outcome:?}");
    };
    let published: Vec<PublishedSubshapes> = subshapes.clone();
    let resolved = resolve_semantic_reference(
        &allowed.document.history,
        &allowed.document,
        &limits,
        allowed_reference,
        published
            .iter()
            .find(|set| set.output == allowed.out_sweep)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(resolved.name, "face:0");

    // A tight tolerance turns the same edit into an explicit refusal, not a silent relink.
    let mut refused = chain(2.0);
    let outcomes = rebuild_chain(&mut refused, &registry).unwrap();
    let signature = face_signature(&outcomes[2], refused.out_sweep);
    bind_reference(
        &mut refused.document.history,
        &limits,
        refused.sweep,
        refused.out_sweep,
        "face:0",
        ReferenceAnchor {
            kind: SubshapeKind::Face,
            fingerprint: signature,
            tolerance_mm: 1.0e-9,
        },
    )
    .unwrap();
    refused
        .document
        .history
        .recipes
        .get_mut(&refused.profile)
        .unwrap()
        .parameters
        .insert("width_mm".into(), length(3.0));
    let mut cache = RecomputeCache::default();
    recompute_registered(
        &mut refused.document,
        &mut cache,
        refused.profile,
        &registry,
    )
    .unwrap();
    let before = refused.document.entities[&refused.out_sweep]
        .geometry
        .clone();
    let outcome =
        recompute_registered(&mut refused.document, &mut cache, refused.sweep, &registry).unwrap();
    let RecomputeOutcome::Failed { reason, .. } = outcome else {
        panic!("tight reference must refuse the rebuild");
    };
    assert_eq!(reason, "stale semantic reference moved");
    assert_eq!(
        refused.document.entities[&refused.out_sweep].geometry, before,
        "a refused reference keeps the previous geometry"
    );
    assert_eq!(
        refused.document.history.recipes[&refused.sweep].state,
        lamynus_core::history::EvaluationState::Failed("stale semantic reference moved".into())
    );
}

#[test]
fn an_unregistered_command_is_refused_before_geometry_runs() {
    let mut document = Document::new("unknown");
    let output = add(&mut document, "Out", curve([0., 0., 0.], [1., 0., 0.]));
    let recipe = typed_feature(&document, "NotAProducer", vec![], vec![output]);
    let id = recipe.id;
    document.history.recipes.insert(id, recipe);
    let registry = reference_registry().unwrap();
    assert_eq!(
        recompute_registered(&mut document, &mut RecomputeCache::default(), id, &registry)
            .unwrap_err(),
        Error::Unsupported("history producer")
    );
}

#[test]
fn snapshot_topology_names_curves_surfaces_and_points() {
    let topology = SnapshotTopology;
    let limits = limits();
    let curve_shapes = topology
        .snapshot_subshapes(
            &Geometry::Curve(Curve::Line {
                start: [0., 0., 0.],
                end: [10., 0., 0.],
                domain: [0., 1.],
            }),
            &limits,
        )
        .unwrap();
    assert_eq!(curve_shapes.len(), 1);
    assert_eq!(curve_shapes[0].name, "curve:0");
    assert_eq!(curve_shapes[0].kind, SubshapeKind::Curve);
    assert!((curve_shapes[0].signature.measure_mm - 10.0).abs() < 1.0e-9);

    let surface = SurfaceSweepBackend
        .sweep(
            &Curve::Circle {
                center: [0., 0., 0.],
                x: [1., 0., 0.],
                y: [0., 1., 0.],
                radius: 5.0,
                domain: [0., std::f64::consts::TAU],
                angle_domain: None,
            },
            &Curve::Circle {
                center: [5., 0., 0.],
                x: [1., 0., 0.],
                y: [0., 0., 1.],
                radius: 0.5,
                domain: [0., std::f64::consts::TAU],
                angle_domain: None,
            },
            false,
            &limits,
        )
        .unwrap();
    let face_shapes = topology.snapshot_subshapes(&surface, &limits).unwrap();
    assert_eq!(face_shapes[0].name, "face:0");
    assert_eq!(face_shapes[0].kind, SubshapeKind::Face);

    let point = topology
        .snapshot_subshapes(&Geometry::Point([1., 2., 3.]), &limits)
        .unwrap();
    assert_eq!(point[0].name, "vertex:0");
    assert_eq!(point[0].kind, SubshapeKind::Vertex);
}

#[test]
fn admitted_brep_topology_preserves_order_and_measures_without_segment_copy() {
    use lamynus_core::brep::{BrepDisplay, BrepTopology};
    let display = BrepDisplay {
        source_sha256: [0; 32], deflection_mm: 0.1,
        points: vec![[0., 0., 0.], [3., 0., 0.], [3., 4., 0.]],
        triangles: vec![[0, 1, 2, 0]], segments: vec![[0, 1, 0], [1, 2, 0]],
        vertices: vec![0, 2],
        topology: BrepTopology { faces: vec![uuid::Uuid::new_v4()],
            edges: vec![uuid::Uuid::new_v4(), uuid::Uuid::new_v4()],
            vertex_ids: vec![uuid::Uuid::new_v4(), uuid::Uuid::new_v4()], face_edges: vec![] }.into(),
    };
    let result = SnapshotTopology.brep_subshapes_admitted(&display, &limits(), &mut |_, _| Ok(())).unwrap();
    assert_eq!(result.iter().map(|shape| shape.name.as_str()).collect::<Vec<_>>(),
        ["edge:0", "face:0", "vertex:0", "vertex:1"]);
    assert_eq!(result[0].signature.start, [0., 0., 0.]);
    assert_eq!(result[0].signature.end, [3., 4., 0.]);
    assert_eq!(result[0].signature.measure_mm, 7.);
    assert_eq!(result[1].signature.measure_mm, 6.);
    assert_eq!(result[3].signature.start, [3., 4., 0.]);
}

#[test]
fn a_geometry_only_producer_still_works_but_cannot_serve_references() {
    // `recompute_feature` remains the closure API; a feature without references rebuilds
    // through it, which keeps the old callers (and the L3-007 tests) valid.
    let mut chain = chain(2.0);
    let mut cache = RecomputeCache::default();
    let outcome = recompute_feature(&mut chain.document, &mut cache, chain.rail, |request| {
        Ok(vec![lamynus_core::associative::RebuiltOutput {
            object: request.outputs[0],
            placement: None,
            pave_frame: None, gem_record: None,
            geometry: Geometry::Curve(Curve::Line {
                start: [0., 0., 0.],
                end: [1., 0., 0.],
                domain: [0., 1.],
            }),
        }])
    })
    .unwrap();
    assert!(matches!(outcome, RecomputeOutcome::Rebuilt { .. }));
}

#[test]
fn a_custom_topology_provider_can_replace_the_snapshot_policy() {
    struct OneFace;
    impl TopologyProvider for OneFace {
        fn subshapes(
            &self,
            _geometry: &Geometry,
            _limits: &Limits,
        ) -> Result<Vec<lamynus_core::associative::Subshape>> {
            Ok(vec![lamynus_core::associative::Subshape {
                name: "face:0".into(),
                kind: SubshapeKind::Face,
                signature: SubshapeSignature {
                    start: [0.; 3],
                    end: [0.; 3],
                    measure_mm: 0.0,
                },
            }])
        }
    }
    let mut registry = ProducerRegistry::with_topology(OneFace);
    registry
        .register("RingRail", lamynus_core::producers::RingRailProducer)
        .unwrap();
    let mut chain = chain(2.0);
    let outcome = recompute_registered(
        &mut chain.document,
        &mut RecomputeCache::default(),
        chain.rail,
        &registry,
    )
    .unwrap();
    let RecomputeOutcome::Rebuilt { subshapes, .. } = outcome else {
        panic!("expected rebuild");
    };
    assert_eq!(subshapes[0].subshapes[0].name, "face:0");
}
