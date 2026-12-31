use lamynus_core::{gem::{GemId, GemInstance, GemSpec}, gem_pave::{PaveProngSource, ProngParams, pave_prongs_for_sources},
    geometry::Transform};

#[test]
fn common_rigid_motion_preserves_shared_prong_reference() {
    let spec = GemSpec::round(2.0, 1.3).unwrap();
    let gems = [GemInstance::at(spec.clone(), [0., 0., 0.]).unwrap(), GemInstance::at(spec, [1.7, 0., 0.]).unwrap()];
    let ids = [GemId::new(), GemId::new()];
    let params = ProngParams::new().unwrap();
    let plan = pave_prongs_for_sources(&gems, &ids, &params).unwrap();
    let site = plan.prongs.into_iter().find(|site| site.gems.len() == 2).unwrap();
    let source = PaveProngSource { site, params, surface: None,
        reference_gems: gems.iter().map(|gem| gem.placement).collect(),
        reference_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        source_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        reference_instances: gems.iter().map(|gem| gem.placement).collect(), base_offset_mm: Some(-0.5), reference_body: Some(Transform::identity()) };
    let rotation = Transform([[0., -1., 0., 4.], [1., 0., 0., 5.], [0., 0., 1., 1.], [0., 0., 0., 1.]]);
    let current: Vec<_> = source.reference_gems.iter().map(|frame| rotation.compose(*frame).unwrap()).collect();
    assert_eq!(source.followed_placement(&current).unwrap(), rotation);
    let restored = PaveProngSource::from_extension(&source.to_extension().unwrap()).unwrap();
    assert_eq!(restored.followed_placement(&current).unwrap(), rotation);
    let mut divergent = current.clone();
    divergent[1] = Transform::translation([5., 0., 0.]).compose(divergent[1]).unwrap();
    assert!(source.followed_placement(&divergent).is_err());
    let mut separated = source.reference_gems.clone();
    separated[1] = Transform::translation([0.1, 0., 0.]).compose(separated[1]).unwrap();
    let moved = source.followed_placement(&separated).unwrap();
    let point = moved.point(source.site.position).unwrap();
    assert!((point[0] - source.site.position[0] - 0.05).abs() < 1e-8);
    let scaled: Vec<_> = source.reference_gems.iter().map(|frame| Transform::scale([2., 2., 2.]).unwrap().compose(*frame).unwrap()).collect();
    assert!(source.followed_placement(&scaled).is_err());
    let mut legacy = source.clone();
    legacy.reference_gems.clear();
    legacy.reference_specs.clear();
    legacy.source_specs.clear();
    legacy.reference_instances.clear();
    legacy.reference_body = None;
    assert!(PaveProngSource::from_extension(&legacy.to_extension().unwrap()).unwrap().followed_placement(&current).is_err());
}

#[test]
fn unshared_prong_moves_to_resized_girdle() {
    let gem = GemInstance::at(GemSpec::round(2., 1.3).unwrap(), [2., 3., 0.]).unwrap();
    let id = GemId::new();
    let params = ProngParams::new().unwrap();
    let site = pave_prongs_for_sources(std::slice::from_ref(&gem), &[id], &params).unwrap().prongs.remove(0);
    let source = PaveProngSource { site, params, surface: None, reference_gems: vec![gem.placement],
        reference_specs: vec![gem.spec.clone()], source_specs: vec![gem.spec.clone()],
        reference_instances: vec![gem.placement], base_offset_mm: Some(-0.5), reference_body: Some(Transform::identity()) };
    let resized = GemSpec::round(3., 1.95).unwrap();
    let placement = source.followed_placement_with_specs(&[gem.placement], &[resized]).unwrap();
    let point = placement.point(source.site.position).unwrap();
    let distance = ((point[0] - 2.).powi(2) + (point[1] - 3.).powi(2)).sqrt();
    assert!((distance - 1.5).abs() < 1e-8);
}

#[test]
fn center_prong_rebuilds_its_body_for_changed_sizes() {
    use lamynus_core::gem_pave::ProngKind;
    let spec = GemSpec::round(2., 1.3).unwrap();
    let points = [[0., 0., 0.], [1.9, 0., 0.], [0.95, 1.9 * 3_f64.sqrt() / 2., 0.]];
    let gems: Vec<_> = points.into_iter().map(|point| GemInstance::at(spec.clone(), point).unwrap()).collect();
    let ids = [GemId::new(), GemId::new(), GemId::new()];
    let params = ProngParams::new().unwrap();
    let site = pave_prongs_for_sources(&gems, &ids, &params).unwrap().prongs.into_iter()
        .find(|site| site.kind == ProngKind::Center).unwrap();
    let source = PaveProngSource { site, params, surface: None,
        reference_gems: gems.iter().map(|gem| gem.placement).collect(),
        reference_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        source_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        reference_instances: gems.iter().map(|gem| gem.placement).collect(),
        base_offset_mm: Some(-0.3), reference_body: Some(Transform::identity()) };
    let before = source.center_body_with_specs(&source.source_specs).unwrap().unwrap();
    let mut resized = source.source_specs.clone();
    resized[0] = GemSpec::round(2.1, 1.365).unwrap();
    let after = source.center_body_with_specs(&resized).unwrap().unwrap();
    assert_ne!(before, after);
    lamynus_core::settings::inspect_oriented_solid(&after).unwrap();
    let placement = source.followed_placement_with_specs(&source.reference_gems, &resized).unwrap();
    assert_ne!(placement, Transform::identity());
}

#[test]
fn history_producer_replays_the_stored_prong_from_source_frames() {
    use lamynus_core::{associative::{InputSnapshot, RebuildRequest}, gem::GemRecord,
        gem_pave::{PAVE_PRONG_HISTORY_COMMAND, pave_prong_body}, geometry::Geometry,
        identity::{DocumentId, HistoryId}, model::{Entity, GEM_PAVE_PRONG_SLOT},
        producers::{FeatureProducer, PaveProngFollowProducer}};
    let spec = GemSpec::round(2.0, 1.3).unwrap();
    let mut first = GemRecord::new(spec.clone()).entity(None).unwrap();
    let mut second = GemRecord::new(spec.clone()).entity(None).unwrap();
    second.placement = Transform::translation([1.7, 0., 0.]);
    let gems = [GemInstance { spec: spec.clone(), placement: first.placement, label: "a".into() },
        GemInstance { spec, placement: second.placement, label: "b".into() }];
    let params = ProngParams::new().unwrap();
    let site = pave_prongs_for_sources(&gems, &[GemId(first.id), GemId(second.id)], &params).unwrap()
        .prongs.into_iter().find(|site| site.gems.len() == 2).unwrap();
    let mesh = pave_prong_body(&site, &params).unwrap();
    let source = PaveProngSource { site, params, surface: None,
        reference_gems: vec![first.placement, second.placement], reference_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        source_specs: gems.iter().map(|gem| gem.spec.clone()).collect(),
        reference_instances: gems.iter().map(|gem| gem.placement).collect(), base_offset_mm: Some(-0.5), reference_body: Some(Transform::identity()) };
    let mut prong = Entity::new("prong", Geometry::Mesh(mesh), None);
    prong.extensions.insert(GEM_PAVE_PRONG_SLOT.into(), source.to_extension().unwrap());
    let mut hash_document = lamynus_core::model::Document::with_template_tolerance("prong cache");
    hash_document.entities.insert(prong.id, prong.clone());
    let old_hash = lamynus_core::associative::output_hash(&hash_document, &[prong.id]).unwrap();
    let mut changed_source = source.clone();
    changed_source.reference_gems[0] = Transform::translation([0.25, 0., 0.]);
    hash_document.entities.get_mut(&prong.id).unwrap().extensions.insert(GEM_PAVE_PRONG_SLOT.into(), changed_source.to_extension().unwrap());
    assert_ne!(old_hash, lamynus_core::associative::output_hash(&hash_document, &[prong.id]).unwrap());
    let motion = Transform::translation([2., 3., 4.]);
    first.placement = motion.compose(first.placement).unwrap();
    second.placement = motion.compose(second.placement).unwrap();
    let mut request = RebuildRequest { recipe: HistoryId::new(), command: PAVE_PRONG_HISTORY_COMMAND.into(),
        document: DocumentId::new(), parameters: Default::default(), outputs: vec![prong.id], output_snapshot: Some(Box::new(prong.clone())),
        inputs: vec![InputSnapshot { role: "gem".into(), object: first.id, entity: first },
            InputSnapshot { role: "gem".into(), object: second.id, entity: second }] };
    let rebuilt = PaveProngFollowProducer.produce(&request).unwrap();
    assert_eq!(rebuilt[0].placement, Some(motion));
    assert_eq!(rebuilt[0].geometry, prong.geometry);
    let mut changed = request.clone();
    let entity = &mut changed.inputs[0].entity;
    let mut record = lamynus_core::gem::gem_record(entity).unwrap();
    record.spec = GemSpec::round(3., 1.95).unwrap();
    entity.extensions.insert(lamynus_core::model::GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let resized = PaveProngFollowProducer.produce(&changed).unwrap();
    let p = resized[0].placement.unwrap().point(source.site.position).unwrap();
    assert!((p[0] - source.site.position[0] - 2.25).abs() < 1e-8);
    request.inputs[1].entity.placement = Transform::identity();
    assert!(PaveProngFollowProducer.produce(&request).is_err());
}
