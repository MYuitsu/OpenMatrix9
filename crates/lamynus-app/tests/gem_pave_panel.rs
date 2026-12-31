// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for the pavé/azure/prong/sphere/springs builders (`LAMYNUS-L2-04-12`).

use lamynus_app::session::{
    Controller, InvocationOrigin,
    gem_pave::{PaveKind, PaveTool, reset_session},
};
use lamynus_core::{
    budget::Limits,
    gem::{GemId, GemRecord, GemSpec, build_mesh, gem_record_in},
    gem_pave::{PaveFeature, PaveParams, PavePattern, PaveStart},
    geometry::{Curve, Geometry, Point3, Transform},
    identity::ObjectId,
    model::{Document, Entity, GEM_EXTENSION_SLOT, GEM_PAVE_EXTENSION_SLOT},
    surface_kernel,
};

fn base_document() -> Document {
    let mut document = Document::with_template_tolerance("pave");
    let gem = lamynus_core::model::Layer::preset(lamynus_core::layers::PresetSlot::new(5).unwrap());
    let curve = lamynus_core::model::Layer::preset(lamynus_core::layers::PresetSlot::new(1).unwrap());
    let curve_id = curve.id;
    document.layer_order = vec![gem.id, curve_id];
    document.layers.insert(gem.id, gem);
    document.layers.insert(curve_id, curve);
    document.current_layer = Some(curve_id);
    document
}

fn add_gem(document: &mut Document, center: Point3) -> ObjectId {
    let spec = GemSpec::round(2.0, 1.3).expect("spec");
    let mesh = build_mesh(&spec).expect("mesh");
    let mut record = GemRecord::new(spec);
    record.gem_id = GemId::new();
    let mut entity = Entity::new("Round", Geometry::Mesh(mesh.mesh), None);
    entity.placement = Transform::translation(center);
    entity.extensions.insert(
        GEM_EXTENSION_SLOT.to_owned(),
        record.as_extension().unwrap(),
    );
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn add_surface(document: &mut Document, size: f64) -> ObjectId {
    let surface = surface_kernel::plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        size,
        size,
        &Limits::default(),
    )
    .expect("plane");
    let entity = Entity::new("surface", Geometry::Surface(surface), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn add_curve(document: &mut Document, curve: Curve) -> ObjectId {
    let entity = Entity::new("guide", Geometry::Curve(curve), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    id
}

fn feature(controller: &Controller, surface: ObjectId) -> Option<PaveFeature> {
    controller
        .document()
        .entities
        .get(&surface)?
        .extensions
        .get(GEM_PAVE_EXTENSION_SLOT)
        .and_then(|extension| PaveFeature::from_extension(extension).ok())
}

fn gem_count(controller: &Controller) -> usize {
    controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record_in(controller.document(), entity.id).is_some())
        .count()
}

#[test]
fn pave_refresh_reports_stones_left_inside_a_new_trim_hole() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut document = base_document();
    let id = add_surface(&mut document, 20.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    // This fixture reconstructs a Controller from a cloned document below;
    // standalone B-rep display registrations are not part of that clone.
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("").unwrap();
    let saved = feature(&controller, id).unwrap();
    let mut document = controller.document().clone();
    let entity = document.entities.get_mut(&id).unwrap();
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: surface.clone(),
        outer: vec![[0.0,0.0], [1.0,0.0], [1.0,1.0], [0.0,1.0]],
        inners: vec![vec![[0.2,0.2], [0.8,0.2], [0.8,0.8], [0.2,0.8]]], reversed: false };
    set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    assert!(!controller.gem_pave_session().unwrap().conflicts.is_empty());
    assert!(controller.submit("").is_err());
    assert_eq!(feature(&controller, id).unwrap().gems, saved.gems);
    assert!(saved.gems.iter().all(|gem| controller.document().entities.contains_key(&gem.object())));
}

#[test]
fn pave_seam_center_in_a_trim_hole_is_rejected() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
    let derivatives = surface_kernel::derivatives(&surface, 0., 0.5, &limits).unwrap();
    let mut entity = Entity::new("cylinder", Geometry::Surface(surface.clone()), None);
    let trim = TrimmedSurface { underlying: surface, outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
        inners: vec![vec![[0.,0.4],[0.02,0.4],[0.02,0.6],[0.,0.6]]], reversed: false };
    set_trimmed_surface(&mut entity, &trim, &limits).unwrap();
    let id = entity.id;
    let mut document = base_document();
    document.entities.insert(id, entity);
    let mut controller = Controller::new(document, limits.clone()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_pave_session_mut().unwrap();
    let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
    params.spacing_mm = derivatives.du.iter().map(|v| v*v).sum::<f64>().sqrt();
    params.pattern = PavePattern::Square;
    params.start_uv = [0.,0.5];
    params.relax_iterations = 0;
    session.recompute(&limits).unwrap();
    assert_eq!(session.world_preview().len(), 0);
    assert!(controller.submit("").is_err());
    assert_eq!(gem_count(&controller), 0);
}

#[test]
fn pave_closed_seam_does_not_duplicate_preview_or_committed_stone() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    for tool in [PaveTool::Auto, PaveTool::Manual] {
      for trimmed in [false, true] {
        let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
        let derivatives = surface_kernel::derivatives(&surface, 0., 0.5, &limits).unwrap();
        let mut entity = Entity::new("cylinder", Geometry::Surface(surface.clone()), None);
        if trimmed {
            let trim = TrimmedSurface { underlying: surface, outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]], inners: vec![], reversed: false };
            set_trimmed_surface(&mut entity, &trim, &limits).unwrap();
        }
        let id = entity.id;
        let mut document = base_document();
        document.entities.insert(id, entity);
        let mut controller = Controller::new(document, limits.clone()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        let session = controller.gem_pave_session_mut().unwrap();
        let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
        params.spacing_mm = derivatives.du.iter().map(|v| v*v).sum::<f64>().sqrt();
        params.pattern = PavePattern::Square;
        params.start_uv = [0.,0.5];
        params.relax_iterations = 0;
        session.recompute(&limits).unwrap();
        assert_eq!(session.world_preview().len(), 1);
        let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
        params.spacing_mm *= 1.0 - 1e-14;
        session.recompute(&limits).unwrap();
        assert_eq!(session.world_preview().len(), 1);
        session.brep = false;
        controller.submit("").unwrap();
        assert_eq!(gem_count(&controller), 1);
        if trimmed {
            controller.select_objects(&[id]).unwrap();
            controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
            controller.gem_pave_refresh().unwrap();
            assert!(controller.gem_pave_session().unwrap().conflicts.is_empty());
            assert!(controller.gem_pave_cancel());
        }
        controller.undo().unwrap();
        assert_eq!(gem_count(&controller), 0);
      }
    }
}

#[test]
fn pave_cylinder_relax_separates_preview_across_seam_and_commits_it() {
    let limits = Limits::default();
    for tool in [PaveTool::Auto, PaveTool::Manual] {
        let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
        let entity = Entity::new("cylinder", Geometry::Surface(surface), None);
        let id = entity.id;
        let mut document = base_document();
        document.entities.insert(id, entity);
        let mut controller = Controller::new(document, limits.clone()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        let session = controller.gem_pave_session_mut().unwrap();
        let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
        params.spacing_mm = 30.;
        params.min_spacing_mm = 1.;
        params.margin_mm = 0.;
        params.start_uv = [0.99,0.5];
        params.seeds = vec![[0.01,0.5]];
        params.relax_iterations = 0;
        session.recompute(&limits).unwrap();
        let dist = |session: &lamynus_app::session::gem_pave::GemPaveSession| {
            let stations = &session.layout.as_ref().unwrap().stations;
            assert_eq!(stations.len(), 2);
            (0..3).map(|i| (stations[0].point[i]-stations[1].point[i]).powi(2)).sum::<f64>().sqrt()
        };
        let before = dist(session);
        let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
        params.relax_iterations = 1;
        session.recompute(&limits).unwrap();
        assert!(dist(session) > before + 1e-5);
        let expected: Vec<_> = session.world_preview().iter().map(|(_, transform)| *transform).collect();
        session.brep = false;
        controller.submit("").unwrap();
        let actual: Vec<_> = controller.document().entities.values().filter(|e| gem_record_in(controller.document(), e.id).is_some()).map(|e| e.placement).collect();
        assert_eq!(actual.len(), 2);
        assert!(expected.iter().all(|p| actual.contains(p)));
        controller.undo().unwrap();
        assert_eq!(gem_count(&controller), 0);
    }
}

#[test]
fn pave_relax_keeps_seed_and_separates_close_preview_and_commit() {
    let limits = Limits::default();
    for tool in [PaveTool::Auto, PaveTool::Manual] {
        let mut document = base_document();
        let id = add_surface(&mut document, 10.);
        let mut controller = Controller::new(document, limits.clone()).unwrap();
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        let session = controller.gem_pave_session_mut().unwrap();
        let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
        params.spacing_mm = 20.;
        params.min_spacing_mm = 1.;
        params.start_uv = [0.5, 0.5];
        params.seeds = vec![[0.56, 0.5]];
        params.margin_mm = 0.;
        params.relax_iterations = 1;
        session.recompute(&limits).unwrap();
        let stations = &session.layout.as_ref().unwrap().stations;
        assert_eq!(stations.len(), 2);
        assert!(stations.iter().any(|s| s.uv == [0.56,0.5]));
        let distance = (0..3).map(|i| (stations[0].point[i]-stations[1].point[i]).powi(2)).sum::<f64>().sqrt();
        assert!(distance > 0.6);
        let expected: Vec<_> = session.world_preview().iter().map(|(_, transform)| *transform).collect();
        session.brep = false;
        controller.submit("").unwrap();
        let actual: Vec<_> = controller.document().entities.values().filter(|e| gem_record_in(controller.document(), e.id).is_some()).map(|e| e.placement).collect();
        assert_eq!(actual.len(), 2);
        assert!(expected.iter().all(|transform| actual.contains(transform)));
        controller.undo().unwrap();
        assert_eq!(gem_count(&controller), 0);
    }
}

#[test]
fn pave_cylinder_seam_preserves_clear_stone_and_checks_hole_across_seam() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let limits = Limits::default();
    for tool in [PaveTool::Auto, PaveTool::Manual] {
        for hole in [false, true] {
            let surface = surface_kernel::cylinder([0.; 3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
            let mut entity = Entity::new("cylinder", Geometry::Surface(surface.clone()), None);
            let trim = TrimmedSurface { underlying: surface, outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
                inners: if hole { vec![vec![[0.004,0.51],[0.006,0.51],[0.006,0.514],[0.004,0.514]]] } else { vec![] }, reversed: false };
            set_trimmed_surface(&mut entity, &trim, &limits).unwrap();
            let id = entity.id;
            let mut document = base_document();
            document.entities.insert(id, entity);
            let mut controller = Controller::new(document, limits.clone()).unwrap();
            controller.select_objects(&[id]).unwrap();
            controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
            let session = controller.gem_pave_session_mut().unwrap();
            let PaveKind::Stone(params) = &mut session.kind else { unreachable!() };
            params.start_uv = [0.99,0.5];
            params.relax_iterations = 0;
            session.recompute(&limits).unwrap();
            let found = session.layout.as_ref().unwrap().stations.iter().any(|s| (s.uv[0]-0.99).abs()<1e-8 && (s.uv[1]-0.5).abs()<1e-8);
            assert_eq!(found, !hole, "tool={tool:?} hole={hole}");
        }
    }
}

#[test]
fn pave_curved_trim_hole_under_girdle_is_not_filled() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    for tool in [PaveTool::Auto, PaveTool::Manual] {
    let limits = Limits::default();
    let surface = surface_kernel::cylinder([0.; 3], [1., 0., 0.], [0., 1., 0.], 3., 8., &limits).unwrap();
    let mut document = base_document();
    let entity = Entity::new("curved pave", Geometry::Surface(surface.clone()), None);
    let id = entity.id;
    document.entities.insert(id, entity);
    let mut untrimmed = Controller::new(document.clone(), limits.clone()).unwrap();
    untrimmed.select_objects(&[id]).unwrap();
    untrimmed.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
    let stations = &untrimmed.gem_pave_session().unwrap().layout.as_ref().unwrap().stations;
    let target = stations.iter().filter(|s| s.uv[0] > 0.2 && s.uv[0] < 0.8 && s.uv[1] > 0.2 && s.uv[1] < 0.8)
        .next().unwrap().uv;
    let interior: Vec<_> = stations.iter().filter(|s| s.uv[0] > 0.2 && s.uv[0] < 0.8 && s.uv[1] > 0.2 && s.uv[1] < 0.8)
        .map(|s| s.uv).collect();
    let mut whole_document = document.clone();
    let whole = TrimmedSurface { underlying: surface.clone(), outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
        inners: vec![], reversed: false };
    set_trimmed_surface(whole_document.entities.get_mut(&id).unwrap(), &whole, &limits).unwrap();
    let mut whole_controller = Controller::new(whole_document, limits.clone()).unwrap();
    whole_controller.select_objects(&[id]).unwrap();
    whole_controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
    let whole_plan = &whole_controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations;
    for uv in &interior {
        assert!(whole_plan.iter().any(|s| (s.uv[0]-uv[0]).abs() < 1e-9 && (s.uv[1]-uv[1]).abs() < 1e-9),
            "a clear interior station must remain");
    }
    let [u,v] = target;
    let hole = vec![[u-0.001,v+0.01], [u+0.001,v+0.01], [u+0.001,v+0.014], [u-0.001,v+0.014]];
    let trim = TrimmedSurface { underlying: surface, outer: vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],
        inners: vec![hole], reversed: false };
    whole_controller.gem_pave_session_mut().unwrap().brep = false;
    whole_controller.submit("").unwrap();
    let saved = feature(&whole_controller, id).unwrap();
    let index = saved.uvs.iter().position(|uv| (uv[0]-u).abs() < 1e-9 && (uv[1]-v).abs() < 1e-9).unwrap();
    let mut changed = whole_controller.document().clone();
    set_trimmed_surface(changed.entities.get_mut(&id).unwrap(), &trim, &limits).unwrap();
    let mut refreshed = Controller::new(changed, limits.clone()).unwrap();
    refreshed.select_objects(&[id]).unwrap();
    refreshed.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
    refreshed.gem_pave_refresh().unwrap();
    assert!(refreshed.gem_pave_session().unwrap().conflicts.contains(&saved.gems[index]));
    assert!(refreshed.submit("").is_err());
    set_trimmed_surface(document.entities.get_mut(&id).unwrap(), &trim, &limits).unwrap();
    let mut controller = Controller::new(document, limits).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
    let plan = &controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations;
    assert!(!plan.is_empty());
    assert!(plan.iter().all(|s| (s.uv[0]-u).abs() > 1e-9 || (s.uv[1]-v).abs() > 1e-9),
        "a hole inside a curved stone footprint must reject that stone");
    let expected = plan.len();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("").unwrap();
    assert_eq!(gem_count(&controller), expected);
    controller.undo().unwrap();
    assert_eq!(gem_count(&controller), 0);
    }
}

#[test]
fn pave_trim_footprints_are_stable_when_surface_uv_domain_is_translated() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    fn preview(shift: f64, tool: PaveTool, select_after: bool) -> Vec<[f64; 3]> {
        let mut document = base_document();
        let id = add_surface(&mut document, 20.);
        let entity = document.entities.get_mut(&id).unwrap();
        let Geometry::Surface(surface) = &mut entity.geometry else { unreachable!() };
        for axis in 0..2 {
            for knot in &mut surface.knots[axis] { *knot += shift; }
            for bound in &mut surface.domain[axis] { *bound += shift; }
        }
        let translate = |points: &[[f64; 2]]| points.iter().map(|uv| [uv[0] + shift, uv[1] + shift]).collect();
        let trim = TrimmedSurface { underlying: surface.clone(),
            outer: translate(&[[0.1,0.1], [0.9,0.1], [0.9,0.9], [0.1,0.9]]),
            inners: vec![translate(&[[0.4,0.4], [0.6,0.4], [0.6,0.6], [0.4,0.6]])], reversed: false };
        set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        if !select_after { controller.select_objects(&[id]).unwrap(); }
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        if select_after { controller.gem_pave_pick_surface(id).unwrap(); }
        let points: Vec<_> = controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations.iter().map(|s| s.point).collect();
        let preview = controller.gem_pave_session().unwrap().world_preview();
        assert_eq!(preview.len(), points.len());
        for (point, (_, transform)) in points.iter().zip(preview) {
            let actual = transform.point([0.; 3]).unwrap();
            assert!((0..3).all(|axis| (point[axis] - actual[axis]).abs() < 1e-8));
        }
        if select_after && shift != 0. {
            controller.gem_pave_session_mut().unwrap().brep = false;
            controller.submit("").unwrap();
            assert_eq!(gem_count(&controller), points.len());
            if tool == PaveTool::Auto {
                let path = std::env::temp_dir().join(format!("lamynus-pave-shifted-{}.lamx", uuid::Uuid::new_v4()));
                controller.save_archive_for_batch(&path).unwrap();
                let mut reopened = Controller::from_file(&path, Limits::default()).unwrap();
                std::fs::remove_file(path).unwrap();
                assert_eq!(gem_count(&reopened), points.len());
                reopened.select_objects(&[id]).unwrap();
                reopened.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
                let PaveKind::Stone(params) = &reopened.gem_pave_session().unwrap().kind else { unreachable!() };
                assert_eq!(params.start_uv, [shift + 0.5, shift + 0.5]);
            }
            controller.undo().unwrap();
            assert_eq!(gem_count(&controller), 0);
        }
        points
    }
    for tool in [PaveTool::Auto, PaveTool::Manual] {
        let base = preview(0., tool, false);
        assert!(!base.is_empty());
        for shift in [-1_000_000., 1_000_000.] {
            for select_after in [false, true] {
                let translated = preview(shift, tool, select_after);
                assert_eq!(translated.len(), base.len(), "UV origin must not change accepted stones");
                for (a, b) in base.iter().zip(translated) {
                    assert!((0..3).all(|axis| (a[axis] - b[axis]).abs() < 1e-6), "{a:?} != {b:?}");
                }
            }
        }
    }
}

#[test]
fn pave_reselecting_same_surface_keeps_start_and_new_surface_uses_its_domain() {
    let mut document = base_document();
    let first = add_surface(&mut document, 20.);
    let second = add_surface(&mut document, 20.);
    let Geometry::Surface(surface) = &mut document.entities.get_mut(&second).unwrap().geometry else { unreachable!() };
    for axis in 0..2 {
        for knot in &mut surface.knots[axis] { *knot += 1_000_000.; }
        for bound in &mut surface.domain[axis] { *bound += 1_000_000.; }
    }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[first]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    let PaveKind::Stone(params) = &mut controller.gem_pave_session_mut().unwrap().kind else { unreachable!() };
    params.start_uv = [0.25, 0.25];
    controller.gem_pave_request_surface().unwrap();
    controller.gem_pave_pick_surface(first).unwrap();
    let PaveKind::Stone(params) = &controller.gem_pave_session().unwrap().kind else { unreachable!() };
    assert_eq!(params.start_uv, [0.25, 0.25]);
    controller.gem_pave_request_surface().unwrap();
    controller.gem_pave_pick_surface(second).unwrap();
    let PaveKind::Stone(params) = &controller.gem_pave_session().unwrap().kind else { unreachable!() };
    assert_eq!(params.start_uv, [1_000_000.5, 1_000_000.5]);
    assert!(controller.gem_pave_session().unwrap().preview_count() > 0);
    let reset = reset_session(controller.gem_pave_session().unwrap(), &Limits::default()).unwrap();
    let PaveKind::Stone(params) = &reset.kind else { unreachable!() };
    assert_eq!(params.start_uv, [1_000_000.5, 1_000_000.5]);
    assert!(reset.preview_count() > 0);
}

#[test]
fn pave_preview_and_refresh_respect_trim_holes_and_reversed_face() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, classify_trim_uv, set_trimmed_surface};
    for tool in [PaveTool::Auto, PaveTool::Manual] {
        let mut document = base_document();
        let id = add_surface(&mut document, 20.0);
        let entity = document.entities.get_mut(&id).unwrap();
        let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
        let trim = TrimmedSurface {
            underlying: surface.clone(),
            outer: vec![[0.1,0.1], [0.9,0.1], [0.9,0.9], [0.1,0.9]],
            inners: vec![vec![[0.35,0.35], [0.65,0.35], [0.65,0.65], [0.35,0.65]]],
            reversed: true,
        };
        set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
        let mut controller = Controller::new(document, Limits::default()).unwrap();
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        controller.gem_pave_pick_surface(id).unwrap();
        let session = controller.gem_pave_session().unwrap();
        let preview = session.layout.as_ref().unwrap();
        assert!(!preview.stations.is_empty());
        let rendered = session.world_preview();
        assert_eq!(rendered.len(), preview.stations.len());
        for (station, (_, transform)) in preview.stations.iter().zip(rendered) {
            assert_eq!(classify_trim_uv(&trim, station.uv).unwrap(), Some(true));
            assert!(station.normal[2] < -0.999 && station.transform.0[2][2] < -0.999);
            assert_eq!(transform, station.transform);
            for point in lamynus_core::gem::girdle_outline(&station.spec).unwrap() {
                let point = transform.point(point).unwrap();
                assert_eq!(classify_trim_uv(&trim, [point[0] / 20., point[1] / 20.]).unwrap(), Some(true));
            }
        }
        controller.submit("").unwrap();
        let saved = feature(&controller, id).unwrap();
        assert!(saved.uvs.iter().all(|uv| classify_trim_uv(&trim, *uv).unwrap() == Some(true)));
        controller.select_objects(&[id]).unwrap();
        controller.dispatch(tool.command(), InvocationOrigin::Cmd).unwrap();
        controller.gem_pave_refresh().unwrap();
        let refreshed = controller.gem_pave_session().unwrap().layout.as_ref().unwrap();
        assert_eq!(refreshed.stations.len(), saved.uvs.len());
        assert!(refreshed.stations.iter().all(|s| s.normal[2] < -0.999));
        controller.submit("").unwrap();
        controller.undo().unwrap();
        assert_eq!(feature(&controller, id).unwrap().gems, saved.gems);
    }
}

#[test]
fn gem_follow_moves_surface_pave_prongs_with_history_and_undo() {
    use lamynus_app::session::gem_placement::FOLLOW;
    use lamynus_core::model::GEM_PAVE_PRONG_SLOT;
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    document.entities.get_mut(&surface).unwrap().placement = Transform::translation([0., 0., -0.5]);
    let first = add_gem(&mut document, [4., 6., 0.]);
    let second = add_gem(&mut document, [8., 6., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, first, second]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let prongs: Vec<_> = before.values().filter(|entity| entity.extension(GEM_PAVE_PRONG_SLOT).is_some()).map(|entity| entity.id).collect();
    assert!(!prongs.is_empty());
    controller.select_objects(&[first, second]).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    assert!(prongs.iter().any(|id| controller.document().entities[id].placement != before[id].placement));
    for id in &prongs {
        let owner = controller.document().history.owner(*id).expect("prong History");
        assert_eq!(controller.document().history.recipes[&owner].state, lamynus_core::history::EvaluationState::Clean);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn gem_follow_pave_child_keeps_its_linked_setting() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, LOAD_STYLE}, gem_placement::FOLLOW};
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("").unwrap();
    let gems = feature(&controller, surface).unwrap().gems;
    let selected = [gems[0].object(), gems[1].object()];
    controller.select_objects(&[selected[0]]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let bezel = linked_setting_styles(&controller, gems[0]).unwrap()[0].objects[0];
    let before = controller.document().entities.clone();
    controller.select_objects(&selected).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    assert_ne!(controller.document().entities[&bezel].placement, before[&bezel].placement);
    let oriented = controller.document().entities[&selected[0]].placement;
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_pave_refresh().unwrap();
    controller.submit("").unwrap();
    let refreshed = controller.document().entities[&selected[0]].placement;
    for i in 0..4 { for j in 0..4 { assert!((oriented.0[i][j] - refreshed.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn gem_follow_pave_child_keeps_orientation_after_refresh() {
    use lamynus_app::session::gem_placement::FOLLOW;
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("").unwrap();
    let gems = feature(&controller, surface).unwrap().gems;
    let selected = [gems[0].object(), gems[1].object()];
    controller.select_objects(&selected).unwrap();
    controller.dispatch(FOLLOW, InvocationOrigin::Cmd).unwrap();
    controller.submit("z").unwrap();
    controller.submit("").unwrap();
    let orientation = controller.document().entities[&selected[0]].placement;
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_pave_refresh().unwrap();
    controller.submit("").unwrap();
    let refreshed = controller.document().entities[&selected[0]].placement;
    for i in 0..4 { for j in 0..4 { assert!((orientation.0[i][j] - refreshed.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&selected[0]].placement, orientation);
}

#[test]
fn gem_control_pave_child_survives_refresh_and_undo() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.);
    let guide = Entity::new("control point", Geometry::Point([25., 25., 10.]), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("").unwrap();
    let gems = feature(&controller, surface).unwrap().gems;
    let gem = gems[0].object();
    let second = gems[1].object();
    let original = controller.document().entities[&gem].placement;
    let original_second = controller.document().entities[&second].placement;
    controller.select_objects(&[gem, second]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    controller.submit("").unwrap();
    let controlled = controller.document().entities[&gem].placement;
    let controlled_second = controller.document().entities[&second].placement;
    assert_ne!(controlled, original);
    assert_ne!(controlled_second, original_second);
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_pave_refresh().unwrap();
    let preview = &controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations[0].transform;
    for i in 0..4 { for j in 0..4 { assert!((preview.0[i][j] - controlled.0[i][j]).abs() < 1e-8); } }
    controller.submit("").unwrap();
    assert_eq!(feature(&controller, surface).unwrap().gems, gems);
    let owner = controller.document().history.owner(gem).expect("Gem Control History");
    assert_eq!(controller.document().history.recipes[&owner].state, lamynus_core::history::EvaluationState::Clean);
    let second_owner = controller.document().history.owner(second).expect("second Gem Control History");
    assert_eq!(controller.document().history.recipes[&second_owner].state, lamynus_core::history::EvaluationState::Clean);
    let actual_second = controller.document().entities[&second].placement;
    for i in 0..4 { for j in 0..4 { assert!((actual_second.0[i][j] - controlled_second.0[i][j]).abs() < 1e-8); } }
    let actual = controller.document().entities[&gem].placement;
    for i in 0..4 { for j in 0..4 { assert!((actual.0[i][j] - controlled.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem].placement, controlled);
    controller.select_objects(&[surface]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_pave_refresh().unwrap();
    controller.submit("").unwrap();
    let moved = controller.document().entities[&gem].placement;
    assert!((moved.0[2][3] - controlled.0[2][3] - 2.).abs() < 1e-8);
    let direction = [25. - moved.0[0][3], 25. - moved.0[1][3], 10. - moved.0[2][3]];
    let length = direction.iter().map(|v| v * v).sum::<f64>().sqrt();
    for row in 0..3 { assert!((moved.0[row][2] + direction[row] / length).abs() < 1e-8); }
    let owner = controller.document().history.owner(gem).unwrap();
    assert_eq!(controller.document().history.recipes[&owner].state, lamynus_core::history::EvaluationState::Clean);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&gem].placement, controlled);
    controller.undo().unwrap();
}

#[test]
fn auto_pave_previews_and_commits_one_feature() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    let session = controller.gem_pave_session().expect("session");
    assert!(session.preview_count() > 20);
    let original_preview = session.world_preview();
    assert_eq!(original_preview.len(), session.preview_count());
    let replacement = GemSpec::round(1.1, 0.7).unwrap();
    controller.gem_pave_session_mut().unwrap().layout.as_mut().unwrap().stations[0].spec = replacement.clone();
    assert!((controller.gem_pave_session().unwrap().world_preview()[0].0.extents_mm[0] - replacement.length_mm).abs() < 1e-6);
    let before = controller.document().entities.len();
    controller.submit("spacing=2.2").expect("option");
    let session = controller.gem_pave_session().unwrap();
    let updated_preview = session.world_preview();
    assert_eq!(updated_preview.len(), session.preview_count());
    assert_ne!(updated_preview.len(), original_preview.len());
    assert!(updated_preview.iter().zip(&session.layout.as_ref().unwrap().stations)
        .all(|((_, transform), station)| *transform == station.transform));
    controller.submit("").expect("apply");
    let stored = feature(&controller, surface).expect("feature");
    assert!(stored.gems.len() > 20);
    assert_eq!(stored.gems.len(), stored.uvs.len());
    assert!(controller.document().entities.len() > before);
    for id in &stored.gems {
        assert!(controller.document().entities.contains_key(&id.object()));
    }
}

#[test]
fn dense_pave_paints_facets_and_updates_them_when_spacing_changes() {
    use eframe::egui::{self, Color32, Shape};
    use lamynus_app::ui::MatrixApp;
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.0);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[surface]).unwrap();
    app.controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    let initial = app.controller.gem_pave_session().unwrap().preview_count();
    assert!(initial > 20);
    let context = egui::Context::default();
    let frame = |app: &mut MatrixApp| {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
            ..Default::default()
        };
        let mut output = context.run_ui(raw, |ui| app.show(ui));
        output.textures_delta.clear();
        output.shapes.iter().filter(|shape| matches!(&shape.shape,
            Shape::LineSegment { stroke, .. } if stroke.color == Color32::from_rgb(255, 196, 92))).count()
    };
    frame(&mut app);
    let before = frame(&mut app);
    assert!(before > initial, "each visible stone should contribute facet lines: {before} for {initial} stones");
    app.controller.submit("spacing=2.2").unwrap();
    let updated = app.controller.gem_pave_session().unwrap().preview_count();
    assert_ne!(initial, updated);
    let after = frame(&mut app);
    assert!(after > updated && after != before, "the rendered facet lines should follow the updated layout");
}

#[test]
fn cancel_and_bad_selection_leave_the_document_untouched() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    let before = controller.document().entities.len();
    assert!(controller.gem_pave_cancel());
    assert_eq!(controller.document().entities.len(), before);
    assert!(feature(&controller, surface).is_none());

    controller.clear_selection();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_pave_needs_surface());
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document().entities.len(), before);
    controller.gem_pave_cancel();
}

#[test]
fn pave_surface_macro_picks_after_open_and_undoes_one_layout() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let before = document.entities.len();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.submit("_gvPaveDialog _Surface").unwrap();
    assert!(controller.gem_pave_needs_surface());
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 0);
    assert_eq!(controller.document().entities.len(), before);
    controller.gem_pave_pick_surface(surface).unwrap();
    assert!(!controller.gem_pave_needs_surface());
    assert!(controller.gem_pave_session().unwrap().preview_count() > 0);
    controller.submit("").unwrap();
    assert!(controller.document().entities.len() > before);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before);
}

#[test]
fn pave_surface_macro_can_replace_a_preselected_surface() {
    let mut document = base_document();
    let first = add_surface(&mut document, 10.0);
    let second = add_surface(&mut document, 12.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[first]).unwrap();
    controller.submit("_gvPaveDialog _Surface").unwrap();
    assert!(controller.gem_pave_needs_surface());
    assert!(controller.submit("").is_err());
    controller.gem_pave_pick_surface(second).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().surface, Some(second));
    controller.submit("").unwrap();
    assert!(feature(&controller, first).is_none());
    assert!(feature(&controller, second).is_some());
}

#[test]
fn undo_redo_restore_the_whole_pave_layout() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 16.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    controller.submit("").expect("apply");
    let count = gem_count(&controller);
    assert!(count > 20);
    controller.undo().expect("undo");
    assert_eq!(gem_count(&controller), 0);
    assert!(feature(&controller, surface).is_none());
    controller.redo().expect("redo");
    assert_eq!(gem_count(&controller), count);
    assert!(feature(&controller, surface).is_some());
}

#[test]
fn editing_the_builder_reuses_existing_child_ids() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 14.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    controller.submit("spacing=2.4").expect("option");
    controller.submit("").expect("apply");
    let first = feature(&controller, surface).unwrap().gems;
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("reopen");
    controller.submit("spacing=2.6").expect("option");
    controller.submit("").expect("apply");
    let second = feature(&controller, surface).unwrap().gems;
    assert!(!second.is_empty());
    assert_eq!(first.len().min(second.len()), second.len().min(first.len()));
    assert_eq!(second[0], first[0]);
    assert_eq!(gem_count(&controller), second.len());
}

#[test]
fn manual_pave_rejects_unachievable_or_invalid_quantity_without_committing() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    for bad in ["count=-1", "count=1.5", "count=nan", "count=1025"] {
        assert!(controller.submit(bad).is_err(), "{bad}");
    }
    controller.submit("count=1024").unwrap();
    let actual = controller.gem_pave_session().unwrap().preview_count();
    assert!(actual > 0 && actual < 1024);
    assert!(controller.submit("").is_err());
    assert!(controller.gem_pave_session().is_some());
    assert!(feature(&controller, surface).is_none());
    assert_eq!(gem_count(&controller), 0);
    controller.submit("count=2").unwrap();
    controller.submit("").unwrap();
    assert_eq!(feature(&controller, surface).unwrap().gems.len(), 2);
}

#[test]
fn manual_pave_honours_the_exact_quantity() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 16.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd)
        .expect("manual opens");
    controller.submit("count=12").expect("count");
    let session = controller.gem_pave_session().expect("session");
    assert_eq!(session.preview_count(), 12);
    controller.submit("").expect("apply");
    assert_eq!(feature(&controller, surface).unwrap().gems.len(), 12);
    controller
        .dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd)
        .expect("reopen manual");
    let reopened = controller.gem_pave_session().expect("session");
    assert_eq!(reopened.quantity, Some(12));
    assert_eq!(reopened.preview_count(), 12);
    controller
        .gem_pave_apply_style("Classic Hex")
        .expect("built-in style");
    assert_eq!(
        controller.gem_pave_session().expect("session").quantity,
        Some(12),
        "an Auto style must not erase the Manual count"
    );
}

#[test]
fn pave_refresh_reloads_a_surface_moved_while_the_builder_is_open() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 8.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.submit("count=4").unwrap();
    controller.submit("").unwrap();
    let ids = feature(&controller, surface).unwrap().gems;
    let original: Vec<_> = ids.iter().map(|id| controller.document().entities[&id.object()].placement).collect();

    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.numeric_move([0., 0., 3.]).unwrap();
    assert!(controller.submit("").is_err(), "stale preview must not commit");
    controller.submit("_Refresh").unwrap();
    let refreshed = controller.gem_pave_session().unwrap().layout.as_ref().unwrap();
    assert_eq!(refreshed.stations.len(), ids.len());
    for (station, before) in refreshed.stations.iter().zip(&original) {
        assert!((station.transform.0[2][3] - before.0[2][3] - 3.).abs() < 1e-6);
    }
    controller.submit("").unwrap();
    assert_eq!(feature(&controller, surface).unwrap().gems, ids);
    for (id, before) in ids.iter().zip(&original) {
        assert!((controller.document().entities[&id.object()].placement.0[2][3] - before.0[2][3] - 3.).abs() < 1e-6);
    }
    controller.undo().unwrap();
    for (id, before) in ids.iter().zip(original) {
        assert_eq!(controller.document().entities[&id.object()].placement, before);
    }
    controller.select_objects(&[surface]).unwrap();
    controller.submit("_gvPaveDialog _Refresh").unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations.len(), ids.len());
    controller.submit("Cancel").unwrap();
}

#[test]
fn refreshing_a_feature_preserves_the_child_ids() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 16.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    controller.submit("spacing=2.2").expect("option");
    controller.gem_pave_session_mut().unwrap().layout.as_mut().unwrap().stations[0].spec =
        GemSpec::round(1.4, 0.91).unwrap();
    controller.submit("").expect("apply");
    let first = feature(&controller, surface).unwrap().gems;
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("reopen");
    controller.gem_pave_refresh().expect("refresh");
    controller.submit("").expect("apply refreshed");
    let second = feature(&controller, surface).unwrap().gems;
    assert_eq!(first, second);
    assert_eq!(gem_record_in(controller.document(), first[0].object()).unwrap().spec.length_mm, 1.4);
}

#[test]
fn pave_refresh_rejects_a_child_changed_after_preview() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let child = feature(&controller, surface).unwrap().gems[0].object();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    controller.select_objects(&[child]).unwrap();
    controller.numeric_move([0., 0., 1.]).unwrap();
    let before = controller.document().clone();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document(), &before);
}

#[test]
fn pave_refresh_checks_trim_using_each_childs_current_size() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let gem = add_gem(&mut document, [1., 5., 0.]);
    let actual = GemSpec::round(1., 0.65).unwrap();
    let mut record = GemRecord::new(actual.clone());
    record.gem_id = GemId(gem);
    let child = document.entities.get_mut(&gem).unwrap();
    child.geometry = Geometry::Mesh(build_mesh(&actual).unwrap().mesh);
    child.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension().unwrap());
    let owner = document.entities.get_mut(&surface).unwrap();
    let Geometry::Surface(source) = &owner.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: source.clone(), outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![], reversed: false };
    set_trimmed_surface(owner, &trim, &Limits::default()).unwrap();
    let mut pave = PaveFeature::new(surface, PaveParams::new(GemSpec::round(4., 2.6).unwrap()).unwrap());
    pave.gems.push(GemId(gem));
    pave.uvs.push([0.1, 0.5]);
    owner.extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    let session = controller.gem_pave_session().unwrap();
    assert!(session.conflicts.is_empty());
    assert_eq!(session.layout.as_ref().unwrap().stations[0].spec, actual);
    controller.submit("").unwrap();
}

#[test]
fn azure_builder_commits_the_closed_preview_body() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let gem = add_gem(&mut document, [2.0, 2.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface, gem]).expect("select");
    controller
        .dispatch(PaveTool::Azure.command(), InvocationOrigin::Cmd)
        .expect("azure opens");
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 1);
    let before = controller.document().entities.len();
    controller.submit("depth=0").expect("zero-depth option");
    controller.submit("hex=on").expect("option");
    let body = controller.gem_pave_session().unwrap().azure_bodies[0].clone();
    let mut edges = std::collections::BTreeMap::new();
    for face in &body.faces {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            let entry = edges.entry((a.min(b), a.max(b))).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += if a < b { 1 } else { -1 };
        }
    }
    assert!(edges.values().all(|(count, orientation)| *count == 2 && *orientation == 0));
    controller.submit("").expect("apply");
    assert_eq!(controller.document().entities.len(), before + 1);
    assert!(controller.document().entities.values().any(|entity|
        entity.label.starts_with("Azure ") && matches!(&entity.geometry, Geometry::Mesh(mesh) if *mesh == body)));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before);
}

#[test]
#[cfg(feature = "occt-brep")]
fn pave_prong_picks_surface_and_gems_and_drops_base_below_surface() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    document.entities.get_mut(&surface).unwrap().placement = Transform::translation([0., 0., -0.5]);
    let gem = add_gem(&mut document, [6., 6., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_pave_needs_surface());
    controller.gem_pave_pick_surface(surface).unwrap();
    assert!(controller.gem_springs_needs_gems());
    controller.gem_springs_pick_gem(gem).unwrap();
    controller.gem_springs_finish_gems().unwrap();
    controller.submit("Drop=0.3").unwrap();
    let session = controller.gem_pave_session().unwrap();
    assert!(!session.prong_bodies.is_empty());
    for body in session.prong_bodies.iter() {
        let min_z = body.vertices.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
        assert!((min_z + 0.8).abs() < 1e-7);
    }
    let bodies = session.prong_bodies.clone();
    let before = controller.document().entities.len();
    controller.gem_pave_apply().unwrap();
    assert_eq!(controller.document().entities.len(), before + bodies.len());
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before);
}

#[test]
fn pave_prong_and_azure_use_nested_scaled_gem_geometry() {
    use lamynus_core::model::Definition;
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let mut leaf = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
    leaf.placement = Transform::translation([3., 0., 0.]);
    let inner = Definition::new("stone", vec![leaf]);
    let member = Entity::new("nested", Geometry::Instance(inner.id), None);
    let outer = Definition::new("group", vec![member]);
    let mut root = Entity::new("occurrence", Geometry::Instance(outer.id), None);
    root.placement = Transform::translation([1., 3., 0.]).compose(Transform::scale([2.; 3]).unwrap()).unwrap();
    let id = root.id;
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    let mut nonuniform = document.clone();
    nonuniform.entities.get_mut(&id).unwrap().placement = Transform::scale([2., 1., 1.]).unwrap();
    let mut rejected = Controller::new(nonuniform, Limits::default()).unwrap();
    rejected.select_objects(&[id]).unwrap();
    assert!(rejected.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).is_err());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_pave_session().unwrap();
    let instance = &session.gem_instances[0];
    assert!((instance.spec.length_mm - 4.).abs() < 1e-8);
    assert_eq!(instance.placement.point([0.; 3]).unwrap(), [7., 3., 0.]);
    let plan = session.prongs.as_ref().unwrap();
    assert!(!plan.prongs.is_empty());
    for site in &plan.prongs {
        let radius = (site.position[0] - 7.).hypot(site.position[1] - 3.);
        assert!((radius - 2.).abs() < 1e-8);
    }
    let bodies = session.prong_bodies.clone();
    controller.submit("").unwrap();
    assert!(bodies.iter().all(|body| controller.document().entities.values().any(|entity|
        matches!(&entity.geometry, Geometry::Mesh(mesh) if mesh == body))));
    controller.undo().unwrap();
    controller.select_objects(&[surface, id]).unwrap();
    controller.dispatch(PaveTool::Azure.command(), InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_pave_session().unwrap();
    let azure = &session.azures.as_ref().unwrap().azures[0];
    let PaveKind::Azure(params) = &session.kind else { panic!("azure parameters") };
    let radius = (azure.top[0][0] - 7.).hypot(azure.top[0][1] - 3.);
    assert!((radius - 2. * params.scale).abs() < 1e-8);
    controller.gem_pave_cancel();
}

#[test]
#[cfg(feature = "occt-brep")]
fn azure_picks_top_bottom_and_gems_then_projects_bottom_to_source() {
    let mut document = base_document();
    let top = add_surface(&mut document, 12.0);
    document.entities.get_mut(&top).unwrap().placement = Transform::translation([0., 0., 0.2]);
    let bottom = add_surface(&mut document, 12.0);
    document.entities.get_mut(&bottom).unwrap().placement = Transform([
        [1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0.1, 1., -3.6], [0., 0., 0., 1.]]);
    let stone = add_gem(&mut document, [6., 6., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Azure.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_pave_needs_surface());
    controller.gem_pave_pick_surface(top).unwrap();
    assert!(controller.gem_pave_session().unwrap().bottom_pick);
    controller.gem_pave_pick_surface(bottom).unwrap();
    assert!(controller.gem_springs_needs_gems());
    controller.gem_springs_pick_gem(stone).unwrap();
    controller.gem_springs_finish_gems().unwrap();
    let plan = controller.gem_pave_session().unwrap().azures.as_ref().unwrap();
    assert!(plan.azures[0].top.iter().all(|p| (p[2] - 0.2).abs() < 1e-7));
    assert!(plan.azures[0].bottom.iter().all(|p| (p[2] - (0.1*p[1] - 3.6)).abs() < 1e-7));
    controller.submit("Size=0").unwrap();
    let session = controller.gem_pave_session().unwrap();
    let apex = session.azures.as_ref().unwrap().azures[0].bottom[0];
    assert_eq!(session.azure_bodies[0].vertices.iter().filter(|p| **p == apex).count(), 1);
    let before = controller.document().entities.len();
    controller.gem_pave_apply().unwrap();
    assert!(controller.document().entities.len() > before);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before);
}

#[test]
#[cfg(feature = "occt-brep")]
fn azure_rejects_bottom_trim_hole_enclosed_by_its_profile() {
    use lamynus_core::rhino_semantics::{set_trimmed_surface, TrimmedSurface};
    let mut document = base_document();
    let top = add_surface(&mut document, 12.);
    let bottom = add_surface(&mut document, 12.);
    let entity = document.entities.get_mut(&bottom).unwrap();
    entity.placement = Transform::translation([0., 0., -3.]);
    let Geometry::Surface(surface) = &entity.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: surface.clone(),
        outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![vec![[0.49,0.49], [0.51,0.49], [0.51,0.51], [0.49,0.51]]], reversed: false };
    set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
    let gem = add_gem(&mut document, [6., 6., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Azure.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_pick_surface(top).unwrap();
    controller.gem_pave_pick_surface(bottom).unwrap();
    controller.gem_springs_pick_gem(gem).unwrap();
    assert!(controller.gem_springs_finish_gems().is_err());
    assert_eq!(controller.document().entities.len(), 3);
}

#[test]
#[cfg(feature = "test-fixtures")]
fn pave_prong_preview_draws_the_committable_bodies() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut document = base_document();
    let gem = add_gem(&mut document, [0., 0., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem]).unwrap();
    app.controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Drop=0.3").unwrap();
    let bodies = app.controller.gem_pave_session().unwrap().prong_bodies.clone();
    assert!(!bodies.is_empty());
    let context = egui::Context::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let screen = view.camera.project(bodies[0].vertices[0], viewport).unwrap().unwrap().screen;
    let expected = egui::pos2(screen[0] as f32, screen[1] as f32);
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_pave_preview_ui(ui, &view, viewport, rect));
    let found = output.shapes.iter().any(|item| match &item.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
        _ => false,
    });
    output.textures_delta.clear();
    assert!(found, "the source vertex appears in the visible preview");
    app.controller.submit("").unwrap();
    for body in bodies.iter() {
        assert!(app.controller.document().entities.values().any(|entity| matches!(&entity.geometry, Geometry::Mesh(mesh) if mesh == body)));
    }
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn prong_builder_previews_closed_bodies_and_prompts_without_selection() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let a = add_gem(&mut document, [2.0, 2.0, 0.0]);
    let b = add_gem(&mut document, [3.7, 2.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface, a, b]).expect("select");
    controller
        .dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd)
        .expect("prong opens");
    for option in ["Height=1.4", "Drop=0.3", "Taper=1.4", "Fillet=0.5"] {
        controller.submit(option).unwrap();
    }
    let preview = controller.gem_pave_session().unwrap().prong_bodies.clone();
    let plan = controller.gem_pave_session().unwrap().prongs.clone().unwrap();
    assert!(!preview.is_empty());
    assert!(plan.prongs.iter().all(|site| site.gems.iter().all(|id| [a, b].contains(&id.object()))));
    assert!(plan.prongs.iter().any(|site| site.gems.len() == 2 && site.gems.contains(&GemId(a)) && site.gems.contains(&GemId(b))));
    for (body, site) in preview.iter().zip(&plan.prongs) {
        let report = lamynus_core::settings::inspect_solid(body).unwrap();
        assert!(report.closed && report.volume_mm3 > 0.);
        let (low, high) = body.vertices.iter().map(|p| p[2]).fold((f64::INFINITY, f64::NEG_INFINITY),
            |(low, high), z| (low.min(z), high.max(z)));
        assert!((low + 0.3).abs() < 1e-8 && (high - 1.4).abs() < 1e-8);
        let radius_at = |z: f64| body.vertices.iter().filter(|p| (p[2] - z).abs() < 1e-8)
            .map(|p| (p[0] - site.position[0]).hypot(p[1] - site.position[1])).fold(0_f64, f64::max);
        assert!((radius_at(-0.3) - site.base_radius_mm).abs() < 1e-8);
        assert!((radius_at(1.4 - 0.5 * site.top_radius_mm) - site.top_radius_mm).abs() < 1e-8);
    }
    let before = controller.document().entities.len();
    controller.submit("").expect("apply");
    assert_eq!(controller.document().entities.len(), before + preview.len());
    let committed: Vec<_> = controller.document().entities.values().filter(|entity| entity.label.starts_with("Pavé Prong"))
        .map(|entity| match &entity.geometry { Geometry::Mesh(mesh) => mesh, _ => panic!("closed prong mesh") }).collect();
    assert_eq!(committed.len(), preview.len());
    assert!(preview.iter().all(|body| committed.contains(&body)));
    let recorded: Vec<_> = controller.document().entities.values().filter_map(|entity|
        entity.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT)).map(|extension|
        lamynus_core::gem_pave::PaveProngSource::from_extension(extension).unwrap()).collect();
    assert_eq!(recorded.len(), preview.len());
    assert!(recorded.iter().all(|source| source.surface == Some(surface)
        && source.site.gems.iter().all(|id| [a, b].contains(&id.object()))));
    for entity in controller.document().entities.values().filter(|entity| entity.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT).is_some()) {
        let owner = controller.document().history.owner(entity.id).expect("prong History owner");
        assert_eq!(controller.document().history.recipes[&owner].command, lamynus_core::gem_pave::PAVE_PRONG_HISTORY_COMMAND);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), before);
    controller.clear_selection();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_pave_needs_surface());
    assert!(controller.gem_pave_apply().is_err());
}

#[test]
fn pave_prong_copy_remaps_its_selected_sources() {
    use lamynus_core::model::GEM_PAVE_PRONG_SLOT;
    let mut document = base_document();
    let a = add_gem(&mut document, [2., 2., 0.]);
    let b = add_gem(&mut document, [3.7, 2., 0.]);
    for id in [a, b] {
        let mut record = gem_record_in(&document, id).unwrap();
        record.gem_id = GemId(id);
        document.entities.get_mut(&id).unwrap().extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension().unwrap());
    }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let shared = controller.document().entities.values().find_map(|entity| {
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(entity.extension(GEM_PAVE_PRONG_SLOT)?).ok()?;
        (source.site.gems.len() == 2).then_some(entity.id)
    }).unwrap();
    controller.select_objects(&[shared]).unwrap();
    assert!(controller.copy_selected_lamynus().is_err());
    let bag = controller.copy_jobbag_objects_lamynus(&[shared]).unwrap();
    let bag_document = lamynus_archive::Archive::decode(&bag, &Limits::default()).unwrap();
    assert!(bag_document.entities.contains_key(&a) && bag_document.entities.contains_key(&b));
    controller.select_objects(&[a, b, shared]).unwrap();
    let bytes = controller.copy_selected_lamynus().unwrap();
    let pasted = controller.paste_lamynus(&bytes).unwrap();
    let prong = *pasted.iter().find(|id| controller.document().entities[id].extension(GEM_PAVE_PRONG_SLOT).is_some()).unwrap();
    let source = lamynus_core::gem_pave::PaveProngSource::from_extension(controller.document().entities[&prong].extension(GEM_PAVE_PRONG_SLOT).unwrap()).unwrap();
    let copied_gems: std::collections::BTreeSet<_> = pasted.iter().copied().filter(|id| *id != prong).collect();
    assert_eq!(source.site.gems.iter().map(|id| id.object()).collect::<std::collections::BTreeSet<_>>(), copied_gems);
    assert!(!copied_gems.contains(&a) && !copied_gems.contains(&b));
    controller.undo().unwrap();
    assert!(pasted.iter().all(|id| !controller.document().entities.contains_key(id)));
}

#[test]
fn gem_control_stages_and_moves_unshared_pave_prongs_together() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let mut document = base_document();
    let gem = add_gem(&mut document, [2., 2., 0.]);
    let guide = Entity::new("control guide", Geometry::Point([6., 2., -4.]), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    let preview = controller.gem_edits_session().unwrap().control_prongs.clone();
    assert!(!preview.is_empty());
    assert!(preview.iter().any(|(stamp, placement)| before[&stamp.object].placement != *placement));
    controller.submit("").unwrap();
    for (stamp, placement) in &preview { assert_eq!(controller.document().entities[&stamp.object].placement, *placement); }
    for (stamp, _) in &preview {
        let owner = controller.document().history.owner(stamp.object).unwrap();
        assert_eq!(controller.document().history.recipes[&owner].state, lamynus_core::history::EvaluationState::Clean);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
    controller.redo().unwrap();
    for (stamp, placement) in &preview { assert_eq!(controller.document().entities[&stamp.object].placement, *placement); }
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: true }), None, GemNorthAxis::YPositive).unwrap();
    assert_eq!(controller.gem_edits_session().unwrap().control_prongs.len(), preview.len());
    controller.submit("").unwrap();
    let before_move = controller.document().entities.clone();
    let stamp = controller.document().stamp(guide_id).unwrap();
    let placement = Transform::translation([0., 2., 0.]).compose(before_move[&guide_id].placement).unwrap();
    controller.request_join_history_edit_worker(lamynus_core::transaction::TransactionRequest::new("move guide",
        vec![lamynus_core::transaction::Mutation::Placement { source: stamp, placement }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(controller.document().entities[&gem].placement, before_move[&gem].placement);
    assert!(preview.iter().all(|(stamp, _)| controller.document().entities[&stamp.object].placement != before_move[&stamp.object].placement));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before_move);
}

#[test]
fn gem_control_rebuilds_shared_prong_for_different_gem_directions() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    use lamynus_core::model::GEM_PAVE_PRONG_SLOT;
    let mut document = base_document();
    let a = add_gem(&mut document, [2., 2., 0.]);
    let b = add_gem(&mut document, [3.7, 2., 0.]);
    let guide = Entity::new("control guide", Geometry::Point([3., 5., -10.]), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let shared = controller.document().entities.values().find_map(|entity| {
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(entity.extension(GEM_PAVE_PRONG_SLOT)?).ok()?;
        (source.site.gems.len() == 2).then_some(entity.id)
    }).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    let preview = controller.gem_edits_session().unwrap().control_prongs.iter()
        .find(|(stamp, _)| stamp.object == shared).unwrap().1;
    assert_ne!(preview, before[&shared].placement);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities[&shared].placement, preview);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn pave_prong_history_follows_gem_resize() {
    use lamynus_core::{model::GEM_PAVE_PRONG_SLOT, transaction::{Mutation, TransactionRequest}};
    let mut document = base_document();
    let gem = add_gem(&mut document, [2., 2., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let stamp = controller.document().stamp(gem).unwrap();
    let entity = &before[&gem];
    let mut record = gem_record_in(controller.document(), gem).unwrap();
    record.spec = GemSpec::round(3., 1.95).unwrap();
    let mut extensions = entity.extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let mesh = build_mesh(&record.spec).unwrap().mesh;
    let request = TransactionRequest::new("resize gem", vec![Mutation::Geometry { source: stamp, geometry: Geometry::Mesh(mesh) },
        Mutation::Extensions { source: stamp, extensions }]);
    controller.request_join_history_edit_worker(request).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let prongs: Vec<_> = before.values().filter(|entity| entity.extension(GEM_PAVE_PRONG_SLOT).is_some()).collect();
    assert!(!prongs.is_empty());
    for entity in prongs {
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(entity.extension(GEM_PAVE_PRONG_SLOT).unwrap()).unwrap();
        let actual = &controller.document().entities[&entity.id];
        let point = actual.placement.point(source.site.position).unwrap();
        assert!(((point[0] - 2.).hypot(point[1] - 2.) - 1.5).abs() < 1e-8);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn center_prong_history_rebuilds_geometry_and_pose_on_resize() {
    use lamynus_core::{gem_pave::ProngKind, model::GEM_PAVE_PRONG_SLOT, transaction::{Mutation, TransactionRequest}};
    let mut document = base_document();
    let a = add_gem(&mut document, [2., 2., 0.]);
    let b = add_gem(&mut document, [3.9, 2., 0.]);
    let c = add_gem(&mut document, [2.95, 2. + 1.9 * 3_f64.sqrt() / 2., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[a, b, c]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let center = before.values().find_map(|entity| {
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(entity.extension(GEM_PAVE_PRONG_SLOT)?).ok()?;
        (source.site.kind == ProngKind::Center).then_some(entity.id)
    }).unwrap();
    let stamp = controller.document().stamp(a).unwrap();
    let mut record = gem_record_in(controller.document(), a).unwrap();
    record.spec = GemSpec::round(2.1, 1.365).unwrap();
    let mut extensions = before[&a].extensions.clone();
    extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let request = TransactionRequest::new("resize gem", vec![Mutation::Geometry { source: stamp,
        geometry: Geometry::Mesh(build_mesh(&record.spec).unwrap().mesh) }, Mutation::Extensions { source: stamp, extensions }]);
    controller.request_join_history_edit_worker(request).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let updated = &controller.document().entities[&center];
    assert_ne!(updated.geometry, before[&center].geometry);
    assert_ne!(updated.placement, before[&center].placement);
    assert_eq!(updated.geometry_revision, before[&center].geometry_revision + 1);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
#[cfg(feature = "occt-brep")]
fn surface_prongs_reproject_for_control_and_surface_history() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::{gem_placement::{GemControlDirection, GemNorthAxis}, model::GEM_PAVE_PRONG_SLOT,
        transaction::{Mutation, TransactionRequest}};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    document.entities.get_mut(&surface).unwrap().placement = Transform::translation([0., 0., -0.5]);
    let gem = add_gem(&mut document, [6., 6., 0.]);
    let guide = Entity::new("guide", Geometry::Point([9., 6., -10.]), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    let session = controller.gem_edits_session().unwrap();
    let staged = session.control_prong_geometry.clone();
    let placements = session.control_prongs.clone();
    assert!(!staged.is_empty() && staged.len() == placements.len());
    controller.submit("").unwrap();
    for (stamp, placement) in &placements {
        let entity = &controller.document().entities[&stamp.object];
        assert_eq!(entity.placement, *placement);
        assert_eq!(entity.geometry, Geometry::Mesh(staged[&stamp.object].clone()));
    }
    let before_move = controller.document().entities.clone();
    let stamp = controller.document().stamp(surface).unwrap();
    let placement = Transform::translation([0., 0., -0.25]).compose(before_move[&surface].placement).unwrap();
    controller.request_join_history_edit_worker(TransactionRequest::new("move surface", vec![Mutation::Placement { source: stamp, placement }])).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(result) = controller.poll_join_history_worker() { result.unwrap(); break; }
        assert!(std::time::Instant::now() < deadline, "History worker timed out");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let prongs: Vec<_> = before_move.values().filter(|entity| entity.extension(GEM_PAVE_PRONG_SLOT).is_some()).collect();
    assert!(!prongs.is_empty());
    assert!(prongs.iter().all(|entity| controller.document().entities[&entity.id].geometry != entity.geometry));
    for old in prongs {
        let entity = &controller.document().entities[&old.id];
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(entity.extension(GEM_PAVE_PRONG_SLOT).unwrap()).unwrap();
        let delta = entity.placement.compose(lamynus_core::top11::inverse_affine(source.reference_body.unwrap()).unwrap()).unwrap();
        let origin = delta.point(source.site.position).unwrap();
        let axis: [f64; 3] = std::array::from_fn(|i| (0..3).map(|j| delta.0[i][j] * source.site.normal[j]).sum());
        let Geometry::Mesh(mesh) = &entity.geometry else { panic!("prong mesh") };
        let bottom = mesh.vertices.iter().map(|vertex| {
            let world = entity.placement.point(*vertex).unwrap();
            (0..3).map(|i| (world[i] - origin[i]) * axis[i]).sum::<f64>()
        }).fold(f64::INFINITY, f64::min);
        let expected = (-0.75 - origin[2]) / axis[2] - source.params.drop_mm;
        assert!((bottom - expected).abs() < 1e-6);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before_move);
}

#[test]
#[cfg(feature = "occt-brep")]
fn control_refuses_prong_preview_when_support_surface_changes() {
    use lamynus_app::session::gem_edits::{CONTROL, GemControlGuide};
    use lamynus_core::gem_placement::{GemControlDirection, GemNorthAxis};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    document.entities.get_mut(&surface).unwrap().placement = Transform::translation([0., 0., -0.5]);
    let gem = add_gem(&mut document, [6., 6., 0.]);
    let guide = Entity::new("guide", Geometry::Point([9., 6., -10.]), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(CONTROL, InvocationOrigin::Cmd).unwrap();
    controller.gem_control_set_guides(Some(GemControlGuide { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), None, GemNorthAxis::YPositive).unwrap();
    assert!(!controller.gem_edits_session().unwrap().control_prongs.is_empty());
    controller.select_objects(&[surface]).unwrap();
    controller.numeric_move([0., 0., -0.25]).unwrap();
    let changed = controller.document().entities.clone();
    assert!(controller.submit("").is_err(), "stale surface must block the staged control");
    assert_eq!(controller.document().entities, changed);
}

#[test]
#[cfg(feature = "occt-brep")]
fn pave_sphere_reuses_identical_brep_sources_without_sharing_gem_identity() {
    let mut controller = Controller::new(base_document(), Limits::default()).unwrap();
    controller.dispatch(PaveTool::Sphere.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("count=24").unwrap();
    let preview: Vec<_> = controller.gem_pave_session().unwrap().sphere.as_ref().unwrap()
        .iter().map(|gem| gem.placement).collect();
    controller.submit("").unwrap();
    let gems: Vec<_> = controller.document().entities.values()
        .filter_map(|entity| gem_record_in(controller.document(), entity.id).map(|record| (entity, record)))
        .collect();
    assert_eq!(gems.len(), 24);
    let Geometry::Brep(first) = &gems[0].0.geometry else { panic!("expected B-rep") };
    let mut identities = std::collections::BTreeSet::new();
    for (entity, record) in &gems {
        let Geometry::Brep(source) = &entity.geometry else { panic!("expected B-rep") };
        assert!(source.shares_validation_payload(first));
        assert!(identities.insert(record.gem_id));
        assert!(preview.contains(&entity.placement));
    }
    controller.undo().unwrap();
    assert_eq!(gem_count(&controller), 0);
    controller.redo().unwrap();
    assert_eq!(gem_count(&controller), 24);
}

#[test]
fn springs_removes_a_gem_owned_by_another_pave_feature_with_undo() {
    let mut document = base_document();
    let active_surface = add_surface(&mut document, 12.0);
    let other_surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    let retained = add_gem(&mut document, [8., 4., 0.]);
    let retained_spec = GemSpec::round(1.5, 0.975).unwrap();
    let retained_entity = document.entities.get_mut(&retained).unwrap();
    retained_entity.geometry = Geometry::Mesh(build_mesh(&retained_spec).unwrap().mesh);
    let mut retained_record = GemRecord::new(retained_spec);
    retained_record.gem_id = GemId(retained);
    retained_entity.extensions.insert(GEM_EXTENSION_SLOT.to_owned(), retained_record.as_extension().unwrap());
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let mut pave = PaveFeature::new(other_surface, PaveParams::new(spec.clone()).unwrap());
    pave.gems.push(GemId(gem));
    pave.uvs.push([0.25, 1. / 3.]);
    pave.gems.push(GemId(retained));
    pave.uvs.push([2. / 3., 1. / 3.]);
    pave.quantity = Some(2);
    document.entities.get_mut(&other_surface).unwrap().extensions.insert(
        GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[active_surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(gem).unwrap();
    assert!(controller.document().entities.contains_key(&gem));
    controller.submit("").unwrap();
    assert!(!controller.document().entities.contains_key(&gem));
    let edited = feature(&controller, other_surface).unwrap();
    assert_eq!(edited.gems, vec![GemId(retained)]);
    assert_eq!(edited.uvs, vec![[2. / 3., 1. / 3.]]);
    assert_eq!(edited.quantity, Some(1));
    controller.undo().unwrap();
    assert!(controller.document().entities.contains_key(&gem));
    assert_eq!(feature(&controller, other_surface).unwrap().gems, vec![GemId(gem), GemId(retained)]);
    controller.redo().unwrap();
    assert_eq!(feature(&controller, other_surface).unwrap().gems, vec![GemId(retained)]);
    let path = std::env::temp_dir().join(format!("lamynus-springs-pave-{}.lamx", uuid::Uuid::new_v4()));
    lamynus_archive::Archive::save(&path, controller.document(), &Limits::default(),
        &lamynus_core::transaction::Cancellation::default()).unwrap();
    let reopened = lamynus_archive::Archive::open(&path, &Limits::default()).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut controller = Controller::new(reopened, Limits::default()).unwrap();
    assert_eq!(feature(&controller, other_surface).unwrap().gems, vec![GemId(retained)]);
    controller.select_objects(&[other_surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    controller.submit("").unwrap();
    assert_eq!(feature(&controller, other_surface).unwrap().gems, vec![GemId(retained)]);
    assert_eq!(gem_record_in(controller.document(), retained).unwrap().spec.length_mm, 1.5);
    assert!(!controller.document().entities.contains_key(&gem));
}

#[test]
fn springs_removing_the_last_pave_gem_clears_recipe_and_undo_restores_it() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let mut pave = PaveFeature::new(surface, PaveParams::new(spec).unwrap());
    pave.gems.push(GemId(gem));
    pave.uvs.push([0.25, 1. / 3.]);
    document.entities.get_mut(&surface).unwrap().extensions.insert(
        GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(gem).unwrap();
    controller.submit("").unwrap();
    assert!(feature(&controller, surface).is_none());
    controller.undo().unwrap();
    assert_eq!(feature(&controller, surface).unwrap().gems, vec![GemId(gem)]);
    assert!(controller.document().entities.contains_key(&gem));
}

#[test]
fn springs_updates_pave_uv_and_size_through_reopen_refresh_and_undo() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    document.entities.get_mut(&gem).unwrap().placement =
        lamynus_core::gem::GemInstance::transform([3., 4., 0.], [0., 0., 37.], 1.).unwrap();
    let removed = add_gem(&mut document, [9., 9., 0.]);
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let mut pave = PaveFeature::new(surface, PaveParams::new(spec).unwrap());
    pave.gems.push(GemId(gem));
    pave.uvs.push([0.25, 1. / 3.]);
    pave.gems.push(GemId(removed));
    pave.uvs.push([0.75, 0.75]);
    pave.quantity = Some(2);
    document.entities.get_mut(&surface).unwrap().extensions.insert(
        GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem, removed]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_springs_move_to(gem, [6., 6., 0.]).unwrap();
    controller.gem_springs_resize_length(gem, 1.5).unwrap();
    controller.gem_springs_remove(removed).unwrap();
    controller.submit("").unwrap();
    let uv = feature(&controller, surface).unwrap().uvs[0];
    assert!((uv[0] - 0.5).abs() < 1e-6 && (uv[1] - 0.5).abs() < 1e-6, "{uv:?}");
    assert_eq!(gem_record_in(controller.document(), gem).unwrap().spec.length_mm, 1.5);
    let edited_pose = controller.document().entities[&gem].placement;
    assert!(!controller.document().entities.contains_key(&removed));
    assert_eq!(feature(&controller, surface).unwrap().quantity, Some(1));
    controller.undo().unwrap();
    assert_eq!(feature(&controller, surface).unwrap().uvs[0], [0.25, 1. / 3.]);
    assert_eq!(gem_record_in(controller.document(), gem).unwrap().spec.length_mm, 2.0);
    assert!(controller.document().entities.contains_key(&removed));
    assert_eq!(feature(&controller, surface).unwrap().quantity, Some(2));
    controller.redo().unwrap();
    let path = std::env::temp_dir().join(format!("lamynus-springs-pave-uv-{}.lamx", uuid::Uuid::new_v4()));
    lamynus_archive::Archive::save(&path, controller.document(), &Limits::default(),
        &lamynus_core::transaction::Cancellation::default()).unwrap();
    let reopened = lamynus_archive::Archive::open(&path, &Limits::default()).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut controller = Controller::new(reopened, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.numeric_move([0., 0., 2.]).unwrap();
    controller.numeric_rotate(lamynus_core::gumball::Axis::X, 30.).unwrap();
    let expected_pose = controller.document().entities[&surface].placement.compose(edited_pose).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    let station = &controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations[0];
    let expected_point = expected_pose.point([0., 0., 0.]).unwrap();
    assert!((0..3).all(|i| (station.point[i] - expected_point[i]).abs() < 1e-5));
    assert_eq!(station.spec.length_mm, 1.5);
    for i in 0..3 { for j in 0..3 { assert!((station.transform.0[i][j] - expected_pose.0[i][j]).abs() < 1e-9); } }
    controller.submit("").unwrap();
    let point = controller.document().entities[&gem].placement.point([0.,0.,0.]).unwrap();
    assert!((0..3).all(|i| (point[i] - expected_point[i]).abs() < 1e-5));
    let refreshed_pose = controller.document().entities[&gem].placement;
    for i in 0..3 { for j in 0..3 { assert!((refreshed_pose.0[i][j] - expected_pose.0[i][j]).abs() < 1e-9); } }
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    let before = controller.document().clone();
    assert!(controller.gem_pave_refresh().is_err());
    assert_eq!(controller.document(), &before);
}

#[test]
fn springs_preserves_pave_orientation_on_a_reversed_trimmed_surface() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    document.entities.get_mut(&gem).unwrap().placement =
        lamynus_core::gem::GemInstance::transform([3., 4., 0.], [0., 0., 25.], 1.).unwrap();
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let owner = document.entities.get_mut(&surface).unwrap();
    let Geometry::Surface(source) = &owner.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: source.clone(), outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![], reversed: true };
    set_trimmed_surface(owner, &trim, &Limits::default()).unwrap();
    let mut pave = PaveFeature::new(surface, PaveParams::new(spec).unwrap());
    pave.gems.push(GemId(gem)); pave.uvs.push([0.25, 1. / 3.]);
    pave.quantity = Some(1);
    owner.extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(gem, [6., 6., 0.]).unwrap();
    controller.submit("").unwrap();
    let expected = controller.document().entities[&gem].placement;
    controller.select_objects(&[surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    let actual = controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations[0].transform;
    for i in 0..3 { for j in 0..3 { assert!((actual.0[i][j] - expected.0[i][j]).abs() < 1e-9); } }
}

#[test]
fn springs_pave_frame_follows_a_deformed_curved_surface() {
    use lamynus_core::geometry::NurbsSurface;
    use lamynus_core::gem_pave::pave_surface_frame;
    let limits = Limits::default();
    let surface = NurbsSurface {
        degree: [2, 2], size: [3, 3],
        poles: (0..3).flat_map(|u| (0..3).map(move |v|
            [4. * u as f64, 4. * v as f64, if u == 1 && v == 1 { 2. } else { 0. }])).collect(),
        weights: vec![1.; 9], knots: [vec![0.,0.,0.,1.,1.,1.], vec![0.,0.,0.,1.,1.,1.]],
        domain: [[0.,1.], [0.,1.]], periodic: [false, false], reversed: false,
    };
    let uv = [0.3, 0.4];
    let base = pave_surface_frame(&surface, uv, false, &limits).unwrap();
    let local = lamynus_core::gem::GemInstance::transform([0.,0.,0.], [0.,0.,29.], 1.).unwrap();
    let mut document = base_document();
    let owner = Entity::new("curved surface", Geometry::Surface(surface.clone()), None);
    let surface_id = owner.id;
    document.entities.insert(surface_id, owner);
    let center = base.point([0.,0.,0.]).unwrap();
    let gem = add_gem(&mut document, center);
    document.entities.get_mut(&gem).unwrap().placement = base.compose(local).unwrap();
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let mut pave = PaveFeature::new(surface_id, PaveParams::new(spec).unwrap());
    pave.gems.push(GemId(gem)); pave.uvs.push(uv); pave.quantity = Some(1);
    document.entities.get_mut(&surface_id).unwrap().extensions.insert(
        GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, limits).unwrap();
    controller.select_objects(&[surface_id, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(gem, center).unwrap();
    controller.submit("").unwrap();
    let stored_uv = feature(&controller, surface_id).unwrap().uvs[0];
    controller.select_objects(&[surface_id]).unwrap();
    controller.numeric_scale(Some(lamynus_core::gumball::Axis::Z), 1.5).unwrap();
    let placed = controller.document().entities[&surface_id].placement;
    let Geometry::Surface(deformed) = lamynus_core::top11::bake_geometry(&Geometry::Surface(surface), placed, &limits).unwrap()
        else { unreachable!() };
    let expected = pave_surface_frame(&deformed, stored_uv, false, &limits).unwrap().compose(local).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    let actual = controller.gem_pave_session().unwrap().layout.as_ref().unwrap().stations[0].transform;
    for i in 0..3 { for j in 0..4 { assert!((actual.0[i][j] - expected.0[i][j]).abs() < 1e-5); } }
    controller.submit("").unwrap();
}

#[test]
fn springs_pave_copy_paste_remaps_owner_and_frame_atomically() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    let guide = add_curve(&mut document, Curve::Line { start: [0.,0.,0.], end: [12.,0.,0.], domain: [0.,1.] });
    let mut record = gem_record_in(&document, gem).unwrap();
    record.gem_id = GemId(gem);
    document.entities.get_mut(&gem).unwrap().extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension().unwrap());
    let mut pave = PaveFeature::new(surface, PaveParams::new(record.spec).unwrap());
    pave.gems.push(GemId(gem)); pave.uvs.push([0.25, 1. / 3.]); pave.quantity = Some(1);
    pave.attractor_source = Some(guide);
    document.entities.get_mut(&surface).unwrap().extensions.insert(GEM_PAVE_EXTENSION_SLOT.to_owned(), pave.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let legacy_bag = controller.copy_jobbag_objects_lamynus(&[gem]).unwrap();
    let legacy_document = lamynus_archive::Archive::decode(&legacy_bag, &Limits::default()).unwrap();
    assert!(legacy_document.entities.contains_key(&gem));
    assert!(legacy_document.entities.contains_key(&surface));
    assert!(legacy_document.entities.contains_key(&guide));
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_session_mut().unwrap().brep = false;
    controller.gem_springs_move_to(gem, [6., 6., 0.]).unwrap();
    controller.submit("").unwrap();
    controller.select_objects(&[gem]).unwrap();
    assert!(controller.copy_selected_lamynus().is_err());
    controller.select_objects(&[surface]).unwrap();
    assert!(controller.copy_selected_lamynus().is_err());
    controller.select_objects(&[surface, gem]).unwrap();
    assert!(controller.copy_selected_lamynus().is_err());
    let bag = controller.copy_jobbag_objects_lamynus(&[gem]).unwrap();
    let bag_document = lamynus_archive::Archive::decode(&bag, &Limits::default()).unwrap();
    assert!(bag_document.entities.contains_key(&gem));
    assert!(bag_document.entities.contains_key(&surface));
    assert!(bag_document.entities.contains_key(&guide));
    controller.select_objects(&[surface, gem, guide]).unwrap();
    let bytes = controller.copy_selected_lamynus().unwrap();
    let pasted = controller.paste_lamynus(&bytes).unwrap();
    assert_eq!(pasted.len(), 3);
    let pasted_surface = *pasted.iter().find(|id| matches!(controller.document().entities[id].geometry, Geometry::Surface(_))).unwrap();
    let pasted_gem = *pasted.iter().find(|id| matches!(controller.document().entities[id].geometry, Geometry::Mesh(_))).unwrap();
    let pasted_guide = *pasted.iter().find(|id| matches!(controller.document().entities[id].geometry, Geometry::Curve(_))).unwrap();
    assert_ne!(pasted_surface, surface);
    assert_ne!(pasted_gem, gem);
    let copied = feature(&controller, pasted_surface).unwrap();
    assert_eq!(copied.surface, pasted_surface);
    assert_eq!(copied.gems, vec![GemId(pasted_gem)]);
    assert_eq!(copied.attractor_source, Some(pasted_guide));
    let frame = lamynus_core::gem_pave::PaveGemFrame::from_extension(
        &controller.document().entities[&pasted_gem].extensions[lamynus_core::model::GEM_PAVE_FRAME_SLOT]).unwrap();
    assert_eq!(frame.surface, pasted_surface);
    assert_eq!(gem_record_in(controller.document(), pasted_gem).unwrap().gem_id, GemId(pasted_gem));
    controller.select_objects(&[pasted_surface]).unwrap();
    controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_refresh().unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 1);
    controller.gem_pave_cancel();
    controller.undo().unwrap();
    assert!(!controller.document().entities.contains_key(&pasted_surface));
    assert!(!controller.document().entities.contains_key(&pasted_gem));
    assert!(!controller.document().entities.contains_key(&pasted_guide));
    assert!(controller.document().entities.contains_key(&surface));
    assert!(controller.document().entities.contains_key(&gem));
}

#[test]
fn springs_refuses_removal_if_a_pave_recipe_cannot_be_read() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let other_surface = add_surface(&mut document, 12.0);
    let gem = add_gem(&mut document, [3., 4., 0.]);
    let spec = gem_record_in(&document, gem).unwrap().spec;
    let mut record = gem_record_in(&document, gem).unwrap();
    record.gem_id = GemId(gem);
    document.entities.get_mut(&gem).unwrap().extensions.insert(GEM_EXTENSION_SLOT.to_owned(), record.as_extension().unwrap());
    let mut extension = PaveFeature::new(other_surface, PaveParams::new(spec).unwrap())
        .to_extension().unwrap();
    extension.payload = "{\"broken\":true}".to_owned();
    document.entities.get_mut(&other_surface).unwrap().extensions.insert(
        GEM_PAVE_EXTENSION_SLOT.to_owned(), extension);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let result = controller.copy_jobbag_objects_lamynus(&[gem]);
    assert!(result.unwrap_err().to_string().contains("Job Bag Pavé ownership"));
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_springs_remove(gem).is_err());
    assert!(controller.document().entities.contains_key(&gem));
    assert!(controller.gem_pave_session().unwrap().spring_removed.is_empty());
}

#[test]
fn springs_cancel_or_stale_source_preserves_pending_additions_and_removals() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let original = add_gem(&mut document, [3., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, original]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    let added = controller.gem_springs_add_at([8., 8., 0.]).unwrap();
    controller.gem_springs_remove(original).unwrap();
    assert!(controller.gem_pave_cancel());
    assert!(controller.document().entities.contains_key(&original));
    assert!(!controller.document().entities.contains_key(&added));
    controller.select_objects(&[surface, original]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(original).unwrap();
    controller.select_objects(&[original]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    assert!(controller.submit("").is_err());
    assert!(controller.document().entities.contains_key(&original));
    assert!(controller.gem_pave_session().unwrap().spring_removed.contains(&original));
}

#[test]
fn springs_adds_and_removes_stones_atomically_with_undo_redo() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [3., 4., 0.]);
    let b = add_gem(&mut document, [8., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, a, b]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    let added = controller.gem_springs_add_at([9., 9., 0.]).unwrap();
    controller.gem_springs_remove(a).unwrap();
    assert!(controller.document().entities.contains_key(&a));
    assert!(!controller.document().entities.contains_key(&added));
    assert!(controller.gem_pave_session().unwrap().spring_removed.contains(&a));
    assert!(controller.gem_springs_request_gems().is_err());
    controller.submit("").unwrap();
    assert!(!controller.document().entities.contains_key(&a));
    assert!(controller.document().entities.contains_key(&added));
    assert!(gem_record_in(controller.document(), added).is_some());
    assert!(controller.document().entities.contains_key(&b));
    controller.undo().unwrap();
    assert!(controller.document().entities.contains_key(&a));
    assert!(!controller.document().entities.contains_key(&added));
    controller.redo().unwrap();
    assert!(!controller.document().entities.contains_key(&a));
    assert!(controller.document().entities.contains_key(&added));
}

#[test]
fn springs_removes_all_and_can_add_back_before_apply() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let original = add_gem(&mut document, [3., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, original]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(original).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 0);
    let added = controller.gem_springs_add_at([8., 8., 0.]).unwrap();
    controller.gem_springs_remove(added).unwrap();
    controller.submit("").unwrap();
    assert!(!controller.document().entities.contains_key(&original));
    assert!(!controller.document().entities.contains_key(&added));
    controller.undo().unwrap();
    assert!(controller.document().entities.contains_key(&original));
}

#[test]
fn springs_resizes_one_stone_proportionally_and_undoes_the_commit() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [3., 4., 0.]);
    let b = add_gem(&mut document, [8., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, a, b]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("Resize=1.5").unwrap();
    let before = controller.gem_pave_session().unwrap().springs.as_ref().unwrap().clone();
    let original = gem_record_in(controller.document(), a).unwrap().spec;
    assert!(controller.gem_springs_resize_length(a, f64::NAN).is_err());
    assert!(controller.gem_springs_resize_length(a, 0.001).is_err());
    assert_eq!(controller.gem_pave_session().unwrap().springs.as_ref().unwrap()[0].spec, before[0].spec);
    controller.gem_springs_resize_length(a, before[0].spec.length_mm * 1.5).unwrap();
    let preview = controller.gem_pave_session().unwrap().springs.as_ref().unwrap();
    assert!((preview[0].spec.length_mm - before[0].spec.length_mm * 1.5).abs() < 1e-8);
    assert!((preview[0].spec.depth_mm() - before[0].spec.depth_mm() * 1.5).abs() < 1e-8);
    assert_eq!(preview[1].spec, before[1].spec);
    assert_eq!(gem_record_in(controller.document(), a).unwrap().spec, original);
    controller.submit("").unwrap();
    assert!((gem_record_in(controller.document(), a).unwrap().spec.length_mm - before[0].spec.length_mm * 1.5).abs() < 1e-8);
    if let Geometry::Mesh(mesh) = &controller.document().entities[&a].geometry {
        let (min, max) = mesh.vertices.iter().fold((f64::INFINITY, f64::NEG_INFINITY),
            |(min, max), point| (min.min(point[0]), max.max(point[0])));
        assert!((max - min - before[0].spec.length_mm * 1.5).abs() < 1e-6);
    }
    controller.undo().unwrap();
    assert_eq!(gem_record_in(controller.document(), a).unwrap().spec, original);
}

#[test]
fn springs_resizes_the_authored_mesh_instead_of_rebuilding_it() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let id = add_gem(&mut document, [4., 4., 0.]);
    let Geometry::Mesh(mesh) = &mut document.entities.get_mut(&id).unwrap().geometry else { unreachable!() };
    mesh.vertices[0][2] *= 0.8;
    let original = mesh.clone();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, id]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(id, 3.).unwrap();
    controller.submit("").unwrap();
    let Geometry::Mesh(actual) = &controller.document().entities[&id].geometry else { panic!("gem mesh changed type") };
    assert_eq!(actual.faces, original.faces);
    for (before, after) in original.vertices.iter().zip(&actual.vertices) {
        for axis in 0..3 { assert!((after[axis] - before[axis] * 1.5).abs() < 1e-8); }
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&id].geometry, Geometry::Mesh(original));
}

#[test]
fn springs_moves_and_resizes_pave_prongs_and_undoes_without_orphaning_them() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let prongs: Vec<_> = before.values().filter(|entity| entity.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT).is_some())
        .map(|entity| entity.id).collect();
    assert!(!prongs.is_empty());
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(gem, [5., 4., 0.]).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    assert!((gem_record_in(controller.document(), gem).unwrap().spec.length_mm - 3.).abs() < 1e-8);
    assert!(prongs.iter().any(|id| controller.document().entities[id].placement != before[id].placement));
    for id in prongs {
        if let Some(owner) = controller.document().history.owner(id) {
            assert_eq!(controller.document().history.recipes[&owner].state, lamynus_core::history::EvaluationState::Clean);
        }
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_removes_prongs_referencing_a_deleted_gem_and_undoes() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let removed = add_gem(&mut document, [4., 4., 0.]);
    let retained = add_gem(&mut document, [5.7, 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[removed, retained]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let removed_prongs: Vec<_> = before.values().filter_map(|body| {
        let source = lamynus_core::gem_pave::PaveProngSource::from_extension(body.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT)?).ok()?;
        source.site.gems.iter().any(|gem| gem.object() == removed).then_some(body.id)
    }).collect();
    assert!(!removed_prongs.is_empty());
    controller.select_objects(&[surface, removed, retained]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(removed).unwrap();
    controller.submit("").unwrap();
    assert!(!controller.document().entities.contains_key(&removed));
    assert!(controller.document().entities.contains_key(&retained));
    assert!(removed_prongs.iter().all(|id| !controller.document().entities.contains_key(id)));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_moves_linked_bezel_with_gem_and_undoes() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let id = gem_record_in(controller.document(), gem).unwrap().gem_id;
    let bezel = linked_setting_styles(&controller, id).unwrap()[0].objects[0];
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(gem, [5., 4., 0.]).unwrap();
    controller.submit("").unwrap();
    let delta = controller.document().entities[&gem].placement.0[0][3] - before[&gem].placement.0[0][3];
    let bezel_delta = controller.document().entities[&bezel].placement.0[0][3] - before[&bezel].placement.0[0][3];
    assert!((delta - bezel_delta).abs() < 1e-8 && delta.abs() > 0.5);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_resizes_linked_bezel_with_gem_and_undoes() {
    use lamynus_app::session::gem_edits::{linked_setting_styles, LOAD_STYLE};
    use lamynus_app::session::head_commands::BezelPayload;
    use lamynus_core::model::SETTINGS_BEZEL_SLOT;
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Bezel").unwrap();
    controller.gem_edits_apply().unwrap();
    let id = gem_record_in(controller.document(), gem).unwrap().gem_id;
    let bezel = linked_setting_styles(&controller, id).unwrap()[0].objects[0];
    let original_length = gem_record_in(controller.document(), gem).unwrap().spec.length_mm;
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    let gem_after = &controller.document().entities[&gem];
    let factor = gem_record_in(controller.document(), gem).unwrap().spec.length_mm / original_length;
    let expected = gem_after.placement.compose(Transform::scale([factor; 3]).unwrap()).unwrap()
        .compose(lamynus_core::top11::inverse_affine(before[&gem].placement).unwrap()).unwrap()
        .compose(before[&bezel].placement).unwrap();
    assert_eq!(controller.document().entities[&bezel].placement, expected);
    let prior = BezelPayload::from_extension(before[&bezel].extension(SETTINGS_BEZEL_SLOT).unwrap()).unwrap();
    let updated = BezelPayload::from_extension(controller.document().entities[&bezel].extension(SETTINGS_BEZEL_SLOT).unwrap()).unwrap();
    assert!((updated.params.top_mm - prior.params.top_mm * factor).abs() < 1e-9);
    assert!((updated.params.height_mm - prior.params.height_mm * factor).abs() < 1e-9);
    let spec = gem_record_in(controller.document(), gem).unwrap().spec;
    let girdle = lamynus_core::settings::head::GemGirdle::from_spec(&spec, &gem_after.placement).unwrap();
    let rebuilt = lamynus_core::settings::bezel::build(&girdle, &updated.params).unwrap();
    let body = &controller.document().entities[&bezel];
    let Geometry::Mesh(mesh) = &body.geometry else { panic!("expected bezel mesh") };
    assert_eq!(mesh.vertices.len(), rebuilt.mesh.vertices.len());
    for (stored, replayed) in mesh.vertices.iter().zip(&rebuilt.mesh.vertices) {
        let world = body.placement.point(*stored).unwrap();
        assert!((0..3).all(|axis| (world[axis] - replayed[axis]).abs() < 1e-7));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_resizes_linked_scallops_and_retains_rebuild_parameters() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, LOAD_STYLE}, head_commands::ScallopPayload};
    use lamynus_core::{model::SETTINGS_SCALLOP_SLOT, settings::{bezel, head::GemGirdle}};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Scallop").unwrap();
    controller.gem_edits_apply().unwrap();
    let gem_id = gem_record_in(controller.document(), gem).unwrap().gem_id;
    let bodies = linked_setting_styles(&controller, gem_id).unwrap()[0].objects.clone();
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    let entity = &controller.document().entities[&gem];
    let spec = gem_record_in(controller.document(), gem).unwrap().spec;
    let payload = ScallopPayload::from_extension(controller.document().entities[&bodies[0]].extension(SETTINGS_SCALLOP_SLOT).unwrap()).unwrap();
    let girdle = GemGirdle::from_spec(&spec, &entity.placement).unwrap();
    let rebuilt = bezel::build_scallop(&girdle, &payload.params).unwrap();
    assert_eq!(bodies.len(), rebuilt.cutters.len());
    for id in bodies {
        let body = &controller.document().entities[&id];
        let Geometry::Mesh(mesh) = &body.geometry else { panic!("expected scallop mesh") };
        assert!(rebuilt.cutters.iter().any(|candidate| candidate.vertices.len() == mesh.vertices.len()
            && mesh.vertices.iter().zip(&candidate.vertices).all(|(vertex, expected)| {
                let world = body.placement.point(*vertex).unwrap();
                (0..3).all(|axis| (expected[axis] - world[axis]).abs() < 1e-7)
            })));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_resizes_linked_head_and_retains_rebuild_parameters() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, LOAD_STYLE}, head_commands::HeadPayload};
    use lamynus_core::{model::SETTINGS_HEAD_SLOT, settings::head::{self, GemGirdle}};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let spec = GemSpec::round(4., 2.48).unwrap();
    let entity = document.entities.get_mut(&gem).unwrap();
    entity.geometry = Geometry::Mesh(build_mesh(&spec).unwrap().mesh);
    let mut record = GemRecord::new(spec);
    record.gem_id = GemId(gem);
    entity.extensions.insert(GEM_EXTENSION_SLOT.into(), record.as_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Head").unwrap();
    controller.gem_edits_apply().unwrap();
    let gem_id = gem_record_in(controller.document(), gem).unwrap().gem_id;
    let bodies = linked_setting_styles(&controller, gem_id).unwrap()[0].objects.clone();
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 6.).unwrap();
    controller.submit("").unwrap();
    let entity = &controller.document().entities[&gem];
    let spec = gem_record_in(controller.document(), gem).unwrap().spec;
    let payload = HeadPayload::from_extension(controller.document().entities[&bodies[0]].extension(SETTINGS_HEAD_SLOT).unwrap()).unwrap();
    let rebuilt = head::build(&GemGirdle::from_spec(&spec, &entity.placement).unwrap(), &payload.params).unwrap();
    let mut meshes: Vec<_> = rebuilt.prongs.into_iter().map(|part| part.mesh).collect();
    meshes.extend(rebuilt.rails.into_iter().map(|part| part.mesh));
    meshes.extend(rebuilt.half_bezel.into_iter().map(|part| part.mesh));
    assert_eq!(bodies.len(), meshes.len());
    for id in bodies {
        let body = &controller.document().entities[&id];
        let Geometry::Mesh(mesh) = &body.geometry else { panic!("expected head mesh") };
        assert!(meshes.iter().any(|candidate| candidate.vertices.len() == mesh.vertices.len()
            && mesh.vertices.iter().zip(&candidate.vertices).all(|(vertex, expected)| {
                let world = body.placement.point(*vertex).unwrap();
                (0..3).all(|axis| (expected[axis] - world[axis]).abs() < 1e-7)
            })));
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_resizes_a_head_with_cut_seats_and_undoes() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, MATCH}, head_commands::HeadPayload};
    use lamynus_core::{model::{SETTINGS_HEAD_SLOT, SETTINGS_HEAD_SEAT_SLOT}, settings::head::{HeadLevel, HeadParams, SeatParams}};
    let mut document = base_document();
    let surface = add_surface(&mut document, 30.);
    let spec = GemSpec::round(6., 3.72).unwrap();
    let mut source = Entity::new("source", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    source.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec.clone()).with_id(GemId(source.id)).as_extension().unwrap());
    let source_id = source.id;
    let mut gem = Entity::new("gem", Geometry::Mesh(build_mesh(&spec).unwrap().mesh), None);
    gem.placement = Transform::translation([10., 10., 0.]);
    gem.extensions.insert(GEM_EXTENSION_SLOT.into(), GemRecord::new(spec).with_id(GemId(gem.id)).as_extension().unwrap());
    let gem_id = gem.id;
    let mut payload = HeadPayload::new("source-head", &format!("gem:{source_id}"), &HeadParams::basket(4), HeadLevel::Overall);
    payload.seat_count = 4;
    payload.seat_params = Some(SeatParams { depth_mm: 0.25, ..SeatParams::default() });
    let mut head = Entity::new("source head", Geometry::Point([0.; 3]), None);
    head.extensions.insert(SETTINGS_HEAD_SLOT.into(), payload.extension().unwrap());
    for entity in [source, gem, head] { document.entities.insert(entity.id, entity); }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem_id, source_id]).unwrap();
    controller.dispatch(MATCH, InvocationOrigin::Cmd).unwrap();
    controller.gem_edits_apply().unwrap();
    let before = controller.document().entities.clone();
    let original = HeadPayload::from_extension(before[&gem_id].extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
    controller.select_objects(&[surface, gem_id]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem_id, 9.).unwrap();
    controller.submit("").unwrap();
    let seat = HeadPayload::from_extension(controller.document().entities[&gem_id].extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
    assert_eq!(seat.seat_count, original.seat_count);
    assert!((seat.seat_params.as_ref().unwrap().depth_mm - original.seat_params.as_ref().unwrap().depth_mm * 1.5).abs() < 1e-9);
    assert!((seat.seat_cut_removed_mm3 - original.seat_cut_removed_mm3 * 1.5_f64.powi(3)).abs() < 1e-9);
    for id in &linked_setting_styles(&controller, GemId(gem_id)).unwrap()[0].objects {
        let head = &controller.document().entities[id];
        assert_eq!(HeadPayload::from_extension(head.extension(SETTINGS_HEAD_SLOT).unwrap()).unwrap(), seat);
    }
    let path = std::env::temp_dir().join(format!("lamynus-spring-seat-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&path).unwrap();
    let reopened = Controller::from_file(&path, Limits::default()).unwrap();
    std::fs::remove_file(path).unwrap();
    let restored = HeadPayload::from_extension(reopened.document().entities[&gem_id].extension(SETTINGS_HEAD_SEAT_SLOT).unwrap()).unwrap();
    assert_eq!(restored, seat);
    assert_eq!(linked_setting_styles(&reopened, GemId(gem_id)).unwrap()[0].feature_id, seat.feature_id);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_resizes_linked_prongs_and_preserves_editable_anchors() {
    use lamynus_app::session::{gem_edits::{linked_setting_styles, LOAD_STYLE}, settings_commands::ProngPayload};
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::prong};
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.);
    let gem = add_gem(&mut document, [8., 8., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(LOAD_STYLE, InvocationOrigin::Cmd).unwrap();
    controller.gem_load_builtin_setting("Lamynus Round Prong").unwrap();
    controller.gem_edits_apply().unwrap();
    let gem_id = gem_record_in(controller.document(), gem).unwrap().gem_id;
    let bodies = linked_setting_styles(&controller, gem_id).unwrap()[0].objects.clone();
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    let center = controller.document().entities[&gem].placement.point([0.; 3]).unwrap();
    for id in bodies {
        let body = &controller.document().entities[&id];
        let payload = ProngPayload::from_extension(body.extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
        let anchor = body.placement.point(payload.site.anchor_center).unwrap();
        assert!((0..3).all(|axis| (anchor[axis] - center[axis]).abs() < 1e-7));
        let rebuilt = prong::build_prong(&payload.site, &payload.params).unwrap();
        let Geometry::Mesh(mesh) = &body.geometry else { panic!("expected prong mesh") };
        assert_eq!(mesh.vertices.len(), rebuilt.vertices.len());
        for (actual, expected) in mesh.vertices.iter().zip(&rebuilt.vertices) {
            assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1e-7));
        }
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[cfg(feature = "occt-brep")]
#[test]
fn springs_resizes_brep_prong_and_preserves_its_anchor() {
    springs_brep_prong_case(false);
}

#[cfg(feature = "occt-brep")]
#[test]
#[ignore = "requires a built, SHA-256-pinned isolated B-rep worker"]
fn springs_brep_prong_survives_save_and_reopen() {
    springs_brep_prong_case(true);
}

#[cfg(feature = "occt-brep")]
fn springs_brep_prong_case(check_archive: bool) {
    use lamynus_app::session::settings_commands::ProngPayload;
    use lamynus_core::{model::SETTINGS_PRONG_SLOT, settings::{gems::{GemRow, GemStone}, prong::{self, ProngMode, ProngParams, ProngSiteKind}}};
    let mut document = base_document();
    let surface = add_surface(&mut document, 20.);
    let gem = add_gem(&mut document, [8., 8., 0.]);
    let gem_id = gem_record_in(&document, gem).unwrap().gem_id;
    let row = GemRow::open(vec![GemStone::round(gem_id.to_string(), [8., 8., 0.], 2., [0., 0., 1.]).unwrap(),
        GemStone::round("other", [14., 8., 0.], 2., [0., 0., 1.]).unwrap()]).unwrap();
    let mut params = ProngParams::default();
    params.mode = ProngMode::GEM_NORTH_DEFAULT;
    let site = prong::place_prongs(&row, &params).unwrap().into_iter()
        .find(|site| matches!(site.kind, ProngSiteKind::Gem { stone: 0 })).unwrap();
    let mesh = prong::build_prong(&site, &params).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let body = lamynus_kernel::brep::from_mesh(&mesh, 0.01, &Limits::default()).unwrap();
    let source = controller.coordinator().register_brep_candidate(body).unwrap();
    let mut prong = Entity::new("brep prong", Geometry::Brep(source), None);
    prong.extensions.insert(SETTINGS_PRONG_SLOT.into(), ProngPayload::new("brep-prong", &site, &params).extension().unwrap());
    let id = prong.id;
    controller.insert_jobbag_entities(vec![prong]).unwrap();
    let before = controller.document().entities.clone();
    let Geometry::Brep(original) = &before[&id].geometry else { panic!("expected B-rep") };
    let original_size = lamynus_kernel::creation::measure(original, &Limits::default()).unwrap().size_mm();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    let body = &controller.document().entities[&id];
    let Geometry::Brep(scaled) = &body.geometry else { panic!("expected B-rep") };
    let size = lamynus_kernel::creation::measure(scaled, &Limits::default()).unwrap().size_mm();
    assert!((0..3).all(|axis| (size[axis] - original_size[axis] * 1.5).abs() < 1e-5));
    let payload = ProngPayload::from_extension(body.extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap();
    let anchor = body.placement.point(payload.site.anchor_center).unwrap();
    let center = controller.document().entities[&gem].placement.point([0.; 3]).unwrap();
    assert!((0..3).all(|axis| (anchor[axis] - center[axis]).abs() < 1e-7));
    if check_archive {
        let expected_source = scaled.source().to_owned();
        let expected_topology = scaled.topology().clone();
        let path = std::env::temp_dir().join(format!("lamynus-spring-brep-prong-{}.lamx", ObjectId::new()));
        controller.save_archive_for_batch(&path).unwrap();
        let reopened = Controller::from_file(&path, Limits::default()).unwrap();
        std::fs::remove_file(path).unwrap();
        let restored = &reopened.document().entities[&id];
        let Geometry::Brep(restored_brep) = &restored.geometry else { panic!("expected restored B-rep") };
        assert_eq!(restored_brep.source(), expected_source);
        assert_eq!(restored_brep.topology(), &expected_topology);
        assert_eq!(ProngPayload::from_extension(restored.extension(SETTINGS_PRONG_SLOT).unwrap()).unwrap(), payload);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
#[cfg(feature = "occt-brep")]
fn springs_reprojects_surface_prongs_after_gem_resize() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    document.entities.get_mut(&surface).unwrap().placement = Transform::translation([0., 0., -0.5]);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let before = controller.document().entities.clone();
    let prongs: Vec<_> = before.values().filter(|entity| entity.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT).is_some())
        .map(|entity| entity.id).collect();
    assert!(!prongs.is_empty());
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_resize_length(gem, 3.).unwrap();
    controller.submit("").unwrap();
    assert!((gem_record_in(controller.document(), gem).unwrap().spec.length_mm - 3.).abs() < 1e-8);
    assert!(prongs.iter().any(|id| controller.document().entities[id].placement != before[id].placement));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
#[cfg(feature = "test-fixtures")]
fn springs_preview_draws_the_resized_authored_mesh() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, scene::RenderBuffers, workspace::ViewId};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let id = add_gem(&mut document, [4., 4., 0.]);
    let Geometry::Mesh(mesh) = &mut document.entities.get_mut(&id).unwrap().geometry else { unreachable!() };
    mesh.vertices[0][0] += 0.123;
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[surface, id]).unwrap();
    app.controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    app.controller.gem_springs_resize_length(id, 3.).unwrap();
    let preview = &app.controller.gem_pave_session().unwrap().springs.as_ref().unwrap()[0];
    let object = app.controller.scene().unwrap().objects.iter().find(|object| object.root == id).unwrap();
    let RenderBuffers::Mesh { vertices, edges, .. } = object.buffers.as_ref() else { panic!("expected mesh") };
    let vertex = vertices[edges[0][0] as usize];
    let world = preview.placement.point(vertex.map(|coordinate| coordinate * 1.5)).unwrap();
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let projected = view.camera.project(world, viewport).unwrap().unwrap().screen;
    let expected = egui::pos2(projected[0] as f32, projected[1] as f32);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let context = egui::Context::default();
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_pave_preview_ui(ui, &view, viewport, rect));
    output.textures_delta.clear();
    assert!(output.shapes.iter().any(|item| match &item.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
        _ => false,
    }), "preview must draw an edge from the scaled authored geometry");
}

#[test]
#[cfg(feature = "test-fixtures")]
fn springs_preview_shows_a_prong_at_its_committed_position() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[gem]).unwrap();
    app.controller.dispatch(PaveTool::Prong.command(), InvocationOrigin::Cmd).unwrap();
    app.controller.submit("").unwrap();
    let prong = app.controller.document().entities.values()
        .find(|entity| entity.extension(lamynus_core::model::GEM_PAVE_PRONG_SLOT).is_some()).unwrap().id;
    app.controller.select_objects(&[surface, gem]).unwrap();
    app.controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    app.controller.gem_springs_move_to(gem, [5., 4., 0.]).unwrap();
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let context = egui::Context::default();
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_pave_preview_ui(ui, &view, viewport, rect));
    output.textures_delta.clear();
    app.controller.submit("").unwrap();
    let entity = &app.controller.document().entities[&prong];
    let Geometry::Mesh(mesh) = &entity.geometry else { panic!("expected prong mesh") };
    let vertices: Vec<_> = mesh.vertices.iter().filter_map(|point| entity.placement.point(*point).ok())
        .filter_map(|point| view.camera.project(point, viewport).ok().flatten())
        .map(|point| egui::pos2(point.screen[0] as f32, point.screen[1] as f32)).collect();
    assert!(output.shapes.iter().any(|item| match &item.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| vertices.iter().any(|vertex| point.distance(*vertex) < 0.01)),
        _ => false,
    }), "preview must include the committed prong geometry");
}

#[test]
fn springs_moves_and_resizes_one_shared_instance_without_changing_definition() {
    use lamynus_core::model::Definition;
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.);
    let member_id = add_gem(&mut document, [1., 0., 0.]);
    let member = document.entities.remove(&member_id).unwrap();
    let accessory = Entity::new("accessory", Geometry::Point([0., 1., 0.]), None);
    let definition = Definition::new("gem and accessory", vec![member, accessory]);
    let definition_id = definition.id;
    document.definitions.insert(definition_id, definition.clone());
    let mut selected = Entity::new("first instance", Geometry::Instance(definition_id), None);
    selected.placement = Transform::translation([3., 4., 0.]);
    let id = selected.id;
    let mut other = Entity::new("second instance", Geometry::Instance(definition_id), None);
    other.placement = Transform::translation([8., 4., 0.]);
    let other_id = other.id;
    document.entities.insert(id, selected);
    document.entities.insert(other_id, other);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, id]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(id, [5., 4., 0.]).unwrap();
    controller.gem_springs_resize_length(id, 3.).unwrap();
    controller.submit("").unwrap();
    let entity = &controller.document().entities[&id];
    assert_eq!(entity.geometry, Geometry::Instance(definition_id));
    let member_center = entity.placement.point([1., 0., 0.]).unwrap();
    assert!((member_center[0] - 5.).abs() < 1e-8 && (member_center[1] - 4.).abs() < 1e-8);
    let scale = (0..3).map(|i| entity.placement.0[i][0].powi(2)).sum::<f64>().sqrt();
    assert!((scale - 1.5).abs() < 1e-8);
    assert_eq!(controller.document().definitions[&definition_id], definition);
    assert_eq!(controller.document().entities[&other_id], before[&other_id]);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_moves_and_locks_a_preview_stone_then_unlocks_it() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [3., 4., 0.]);
    let b = add_gem(&mut document, [5., 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let original_geometry = [controller.document().entities[&a].geometry.clone(), controller.document().entities[&b].geometry.clone()];
    controller.select_objects(&[surface, a, b]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    let before = controller_centers(controller.document(), &[a, b]);
    controller.gem_springs_move_to(a, [4.3, 4., 0.]).unwrap();
    let session = controller.gem_pave_session().unwrap();
    let preview = session.springs.as_ref().unwrap();
    assert!(session.spring_locked.contains(&a));
    assert!((preview[0].placement.0[0][3] - 4.3).abs() < 1e-6);
    assert!(preview[1].placement.0[0][3] > 5.5);
    assert_eq!(controller_centers(controller.document(), &[a, b]), before);
    controller.gem_springs_toggle_lock(a).unwrap();
    assert!(!controller.gem_pave_session().unwrap().spring_locked.contains(&a));
    controller.gem_springs_move_to(b, [4.7, 4., 0.]).unwrap();
    let preview = controller.gem_pave_session().unwrap().springs.as_ref().unwrap();
    assert!(preview[0].placement.0[0][3] < 4.0);
    assert!((preview[1].placement.0[0][3] - 4.7).abs() < 1e-6);
    controller.submit("").unwrap();
    assert_ne!(controller_centers(controller.document(), &[a, b]), before);
    assert_eq!(controller.document().entities[&a].geometry, original_geometry[0]);
    assert_eq!(controller.document().entities[&b].geometry, original_geometry[1]);
    controller.undo().unwrap();
    assert_eq!(controller_centers(controller.document(), &[a, b]), before);
}

#[test]
fn springs_updates_the_surface_link_when_moving_a_gem() {
    use lamynus_core::gem_placement::{PlacementLink, PlacementSource};
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let gem = add_gem(&mut document, [4., 4., 1.]);
    let gem_id = gem_record_in(&document, gem).unwrap().gem_id;
    let link = PlacementLink::new(gem_id, PlacementSource::Surface { id: surface },
        0., 0., 1, 2., 0.).unwrap().with_uv([0.4, 0.4]).unwrap();
    document.entities.get_mut(&gem).unwrap().extensions.insert(
        lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), link.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_move_to(gem, [5., 4., 0.]).unwrap();
    controller.submit("").unwrap();
    let extension = controller.document().entities[&gem].extension(lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT).unwrap();
    let updated = PlacementLink::from_extension(extension).unwrap();
    let uv = updated.uv.unwrap();
    assert!((uv[0] - 0.5).abs() < 1e-8 && (uv[1] - 0.4).abs() < 1e-8);
    assert!(!controller.events().events().iter().any(|event|
        event.kind == lamynus_app::command_events::EventKind::Warn && event.command == PaveTool::Springs.command()));
    let after = controller.document().entities[&gem].placement;
    controller.select_objects(&[gem]).unwrap();
    controller.dispatch(lamynus_app::session::gem_placement::REFRESH_LINKS, InvocationOrigin::Cmd).unwrap();
    controller.submit("").unwrap();
    let replayed = controller.document().entities[&gem].placement;
    for i in 0..4 { for j in 0..4 { assert!((after.0[i][j] - replayed.0[i][j]).abs() < 1e-8); } }
    controller.undo().unwrap();
    controller.undo().unwrap();
}

#[test]
fn springs_removes_independent_surface_link_and_undoes() {
    use lamynus_core::gem_placement::{PlacementLink, PlacementSource};
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.);
    let gem = add_gem(&mut document, [4., 4., 0.]);
    let gem_id = gem_record_in(&document, gem).unwrap().gem_id;
    let link = PlacementLink::new(gem_id, PlacementSource::Surface { id: surface }, 0., 0.,
        document.entities[&surface].geometry_revision, 2., 0.).unwrap().with_uv([0.4, 0.4]).unwrap();
    document.entities.get_mut(&gem).unwrap().extensions.insert(
        lamynus_core::model::GEM_PLACEMENT_EXTENSION_SLOT.into(), link.to_extension().unwrap());
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities.clone();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_springs_remove(gem).unwrap();
    controller.submit("").unwrap();
    assert!(!controller.document().entities.contains_key(&gem));
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, before);
}

#[test]
fn springs_refuses_a_gem_projected_into_a_trim_hole() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let gem = add_gem(&mut document, [5., 5., 0.]);
    let entity = document.entities.get_mut(&surface).unwrap();
    let Geometry::Surface(source) = &entity.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: source.clone(),
        outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![vec![[0.4,0.4], [0.6,0.4], [0.6,0.6], [0.4,0.6]]], reversed: false };
    set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    controller.gem_pave_pick_surface(surface).unwrap();
    controller.gem_springs_pick_gem(gem).unwrap();
    let before = controller.document().entities[&gem].placement;
    assert!(controller.submit("").is_err());
    assert!(controller.gem_springs_needs_gems());
    assert_eq!(controller.document().entities[&gem].placement, before);
}

#[test]
fn springs_rejects_new_stones_in_trim_holes() {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface};
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let gem = add_gem(&mut document, [2., 2., 0.]);
    let entity = document.entities.get_mut(&surface).unwrap();
    let Geometry::Surface(source) = &entity.geometry else { unreachable!() };
    let trim = TrimmedSurface { underlying: source.clone(),
        outer: vec![[0.,0.], [1.,0.], [1.,1.], [0.,1.]],
        inners: vec![vec![[0.4,0.4], [0.6,0.4], [0.6,0.6], [0.4,0.6]]], reversed: false };
    set_trimmed_surface(entity, &trim, &Limits::default()).unwrap();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, gem]).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd).unwrap();
    assert!(controller.gem_springs_add_at([5., 5., 0.]).is_err());
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 1);
    assert!(controller.gem_springs_add_at([8., 8., 0.]).is_ok());
}

#[test]
fn springs_viewport_clicks_pick_surface_and_multiple_gems() {
    use lamynus_app::{ui::MatrixApp, ui_replay::replay_app};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    use serde_json::json;
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [3., 3., 0.]);
    let b = add_gem(&mut document, [7., 3., 0.]);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Menu).unwrap();
    let size = [1280., 800.];
    replay_app(&mut app, size, 1., &[json!({"click": [500., 120.]})]).unwrap();
    let probe = replay_app(&mut app, size, 1., &[json!({"click": [500., 120.]})]).unwrap();
    let view = probe["steps"][1]["views"].as_array().unwrap().iter()
        .find(|view| view["view"] == ViewId::LookingDown.title()).unwrap();
    let rect: [f64; 4] = serde_json::from_value(view["rect"].clone()).unwrap();
    let viewport = Viewport { origin: [rect[0], rect[1]], size: [rect[2], rect[3]] };
    let camera = app.controller.workspace.views[&ViewId::LookingDown].camera.clone();
    let screen = |point| camera.project(point, viewport).unwrap().unwrap().screen;
    let picked = replay_app(&mut app, size, 1., &[json!({"click": screen([1., 1., 0.])})]).unwrap();
    assert_eq!(app.controller.gem_pave_session().unwrap().surface, Some(surface), "frame {}", picked["steps"][1]);
    assert!(app.controller.gem_springs_needs_gems());
    replay_app(&mut app, size, 1., &[json!({"click": screen([3., 3., 0.3])}),
        json!({"click": screen([7., 3., 0.3])})]).unwrap();
    assert_eq!(app.controller.gem_pave_session().unwrap().gems, vec![a, b]);
    app.controller.submit("").unwrap();
    assert_eq!(app.controller.gem_pave_session().unwrap().preview_count(), 2);
    let before = controller_centers(app.controller.document(), &[a, b]);
    replay_app(&mut app, size, 1., &[json!({"drag": {"from": screen([3.,3.,0.]),
        "to": screen([4.,4.,0.]), "steps": 8}})]).unwrap();
    let session = app.controller.gem_pave_session().unwrap();
    assert!(session.spring_locked.contains(&a));
    let moved = session.springs.as_ref().unwrap()[0].placement.point([0.,0.,0.]).unwrap();
    assert!((moved[0] - 4.).abs() < 0.1 && (moved[1] - 4.).abs() < 0.1, "{moved:?}");
    assert_eq!(controller_centers(app.controller.document(), &[a, b]), before);
    replay_app(&mut app, size, 1., &[json!({"click": screen(moved), "ctrl": true})]).unwrap();
    assert!(!app.controller.gem_pave_session().unwrap().spring_locked.contains(&a));
    let before_size = app.controller.gem_pave_session().unwrap().springs.as_ref().unwrap()[0].spec.length_mm;
    replay_app(&mut app, size, 1., &[json!({"drag": {"from": screen([moved[0] + before_size * 0.5,moved[1],moved[2]]),
        "to": screen([moved[0] + before_size * 0.75,moved[1],moved[2]]), "steps": 8, "shift": true}})]).unwrap();
    let size_after = app.controller.gem_pave_session().unwrap().springs.as_ref().unwrap()[0].spec.length_mm;
    assert!(size_after > before_size * 1.25, "before {before_size} after {size_after}");
    assert_eq!(controller_centers(app.controller.document(), &[a, b]), before);
    replay_app(&mut app, size, 1., &[json!({"click": screen([10.,10.,0.]), "alt": true})]).unwrap();
    let session = app.controller.gem_pave_session().unwrap();
    assert_eq!(session.preview_count(), 3, "{}", app.status.message());
    let added = *session.spring_added.iter().next().unwrap();
    let index = session.gems.iter().position(|id| *id == added).unwrap();
    let center = session.springs.as_ref().unwrap()[index].placement.point([0.,0.,0.]).unwrap();
    replay_app(&mut app, size, 1., &[json!({"click": screen(center), "alt": true})]).unwrap();
    assert_eq!(app.controller.gem_pave_session().unwrap().preview_count(), 2);
    let session = app.controller.gem_pave_session().unwrap();
    let index = session.gems.iter().position(|id| *id == a).unwrap();
    let center = session.springs.as_ref().unwrap()[index].placement.point([0.,0.,0.]).unwrap();
    replay_app(&mut app, size, 1., &[json!({"click": screen(center), "alt": true})]).unwrap();
    assert!(app.controller.gem_pave_session().unwrap().spring_removed.contains(&a));
    assert!(app.controller.document().entities.contains_key(&a));
    app.controller.submit("").unwrap();
    assert!(!app.controller.document().entities.contains_key(&a));
    app.controller.undo().unwrap();
    assert!(app.controller.document().entities.contains_key(&a));
}

#[test]
fn springs_selects_surface_and_gems_after_open_and_undoes_as_one_edit() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let a = add_gem(&mut document, [4., 4., 0.]);
    let b = add_gem(&mut document, [4.5, 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Springs.command(), InvocationOrigin::Menu).unwrap();
    assert!(controller.gem_pave_needs_surface());
    assert!(controller.submit("").is_err());
    controller.gem_pave_pick_surface(surface).unwrap();
    assert!(controller.gem_springs_needs_gems());
    assert!(controller.gem_springs_pick_gem(surface).is_err());
    controller.gem_springs_pick_gem(a).unwrap();
    controller.gem_pave_request_surface().unwrap();
    assert!(controller.submit("").is_err());
    assert!(controller.gem_springs_pick_gem(b).is_err());
    controller.gem_pave_pick_surface(surface).unwrap();
    assert!(controller.gem_springs_needs_gems());
    assert_eq!(controller.gem_pave_session().unwrap().gems, vec![a]);
    controller.gem_springs_pick_gem(b).unwrap();
    controller.gem_springs_pick_gem(b).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().gems, vec![a]);
    controller.gem_springs_pick_gem(b).unwrap();
    controller.submit("").unwrap();
    assert!(!controller.gem_springs_needs_gems());
    assert_eq!(controller.gem_pave_session().unwrap().preview_count(), 2);
    let before = controller_centers(controller.document(), &[a, b]);
    controller.submit("").unwrap();
    assert_ne!(controller_centers(controller.document(), &[a, b]), before);
    controller.undo().unwrap();
    assert_eq!(controller_centers(controller.document(), &[a, b]), before);
}

#[test]
fn springs_macro_can_pick_gems_first_and_rejects_stale_gem() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let a = add_gem(&mut document, [4., 4., 0.]);
    let b = add_gem(&mut document, [4.5, 4., 0.]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.submit("_gvGemSprings _Gems").unwrap();
    assert!(controller.gem_springs_needs_gems());
    controller.gem_springs_pick_gem(a).unwrap();
    controller.gem_springs_pick_gem(b).unwrap();
    controller.submit("").unwrap();
    assert!(controller.gem_pave_needs_surface());
    controller.gem_pave_pick_surface(surface).unwrap();
    controller.select_objects(&[a]).unwrap();
    controller.numeric_move([0., 1., 0.]).unwrap();
    let before = controller_centers(controller.document(), &[a, b]);
    assert!(controller.gem_springs_move_to(a, [4., 3., 0.]).is_err());
    assert!(controller.gem_springs_toggle_lock(a).is_err());
    assert!(controller.gem_springs_resize_length(a, 2.5).is_err());
    assert!(controller.submit("").is_err());
    assert_eq!(controller_centers(controller.document(), &[a, b]), before);
    assert!(controller.gem_pave_session().is_some());
}

#[test]
fn sphere_builder_previews_and_commits_without_a_surface() {
    let document = base_document();
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller
        .dispatch(PaveTool::Sphere.command(), InvocationOrigin::Cmd)
        .expect("sphere opens");
    controller.submit("count=24").expect("count");
    let session = controller.gem_pave_session().expect("session");
    assert_eq!(session.preview_count(), 24);
    controller.submit("").expect("apply");
    assert_eq!(gem_count(&controller), 24);
}

#[test]
fn gem_springs_move_stones_and_undo_restores_them() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [2.0, 2.0, 0.0]);
    let b = add_gem(&mut document, [2.3, 2.0, 0.0]);
    let before = controller_centers(&document, &[a, b]);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface, a, b]).expect("select");
    controller
        .dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd)
        .expect("springs opens");
    controller.submit("").expect("apply");
    let after = controller_centers(controller.document(), &[a, b]);
    assert!(
        distance(after[0], after[1]) > distance(before[0], before[1]),
        "{before:?} -> {after:?}"
    );
    controller.undo().expect("undo");
    let restored = controller_centers(controller.document(), &[a, b]);
    assert!((distance(restored[0], restored[1]) - distance(before[0], before[1])).abs() < 1.0e-9);
}

fn controller_centers(document: &Document, ids: &[ObjectId]) -> Vec<Point3> {
    ids.iter()
        .map(|id| {
            let placement = document.entities.get(id).unwrap().placement;
            [placement.0[0][3], placement.0[1][3], placement.0[2][3]]
        })
        .collect()
}

fn distance(a: Point3, b: Point3) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

#[test]
fn matrix_pave_aliases_and_macro_options_use_shared_sessions() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 8.0);
    let a = add_gem(&mut document, [2.0, 2.0, 0.0]);
    let b = add_gem(&mut document, [4.0, 2.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    for (command, expected) in [
        ("_gvPaveDialog _Spacing=2.2", PaveTool::Auto),
        ("_gvPaveBuilder _Pattern=_Square", PaveTool::Manual),
        ("_gvPaveAzureBuilder _Hex=_On", PaveTool::Azure),
        ("_gvPaveProngBuilder _Height=1.5", PaveTool::Prong),
        ("_gvPaveSphere _Radius=8", PaveTool::Sphere),
        ("_gvGemSprings _Spacing=2.2", PaveTool::Springs),
        ("_BuilderPaveDialog _Spacing=2.2", PaveTool::Auto),
        ("_BuilderPaveBuilder _Pattern=_Square", PaveTool::Manual),
        ("_BuilderPaveAzureBuilder _Hex=_On", PaveTool::Azure),
        ("_BuilderPaveProngBuilder _Height=1.5", PaveTool::Prong),
        ("_BuilderPaveSphere _Radius=8", PaveTool::Sphere),
        ("_BuilderGemSprings _Spacing=2.2", PaveTool::Springs),
    ] {
        controller.select_objects(&[surface, a, b]).unwrap();
        controller.submit(command).unwrap_or_else(|error| panic!("{command}: {error}"));
        let session = controller.gem_pave_session().unwrap();
        assert_eq!(session.tool, expected);
        match (&session.kind, expected) {
            (PaveKind::Stone(params), PaveTool::Auto) => assert_eq!(params.spacing_mm, 2.2),
            (PaveKind::Stone(params), PaveTool::Manual) => assert_eq!(params.pattern, PavePattern::Square),
            (PaveKind::Azure(params), PaveTool::Azure) => assert!(params.hexagonal),
            (PaveKind::Prong(params), PaveTool::Prong) => assert_eq!(params.height_mm, 1.5),
            (PaveKind::Sphere(params), PaveTool::Sphere) => assert_eq!(params.radius_mm, 8.0),
            (PaveKind::Spring(params), PaveTool::Springs) => assert_eq!(params.spacing_mm, 2.2),
            _ => panic!("wrong pave session for {command}"),
        }
        controller.submit("cancel").unwrap();
    }
    controller.select_objects(&[surface]).unwrap();
    assert!(controller.submit("_gvPaveDialog _Enter _Spacing=2").is_err());
    assert!(controller.gem_pave_session().is_none());
    assert!(controller.submit("_gvPaveDialog _Invalid=1").is_err());
    assert!(controller.gem_pave_session().is_none());
}

#[test]
fn typed_commands_and_reset_share_the_same_handler() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller.select_objects(&[surface]).expect("select");
    controller.submit("gvPaveDialog").expect("typed auto");
    assert!(controller.gem_pave_session().is_some());
    controller.submit("cancel").expect("cancel");
    controller.submit("gvPaveBuilder").expect("typed manual");
    assert!(controller.gem_pave_session().is_some());
    controller.submit("cancel").expect("cancel");
    controller.submit("gvPaveSphere").expect("typed sphere");
    assert!(controller.gem_pave_session().is_some());
    controller.submit("cancel").expect("cancel");
    controller.select_objects(&[surface]).expect("select");
    controller.submit("gvPaveDialog").expect("typed auto");
    let mut session = controller.gem_pave_session().unwrap().clone();
    assert_eq!(session.kind.stone_pattern(), Some(PavePattern::Hex));
    session.quantity = Some(4);
    let tight = Limits { max_points: 1, ..*controller.coordinator().limits() };
    let before = session.summary();
    assert!(reset_session(&session, &tight).is_err());
    assert_eq!(session.quantity, Some(4));
    assert_eq!(session.summary(), before);
    let reset = reset_session(&session, controller.coordinator().limits()).unwrap();
    assert_eq!(reset.quantity, None);
    controller.gem_pave_set(session).unwrap();
    controller.gem_pave_text("reset").unwrap().unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().quantity, None);
}

#[test]
fn selected_curves_supply_the_attractor_and_closed_edges() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 10.0);
    let attractor = add_curve(
        &mut document,
        Curve::Line {
            start: [5.0, 0.0, 0.0],
            end: [5.0, 10.0, 0.0],
            domain: [0.0, 1.0],
        },
    );
    let edge = add_curve(
        &mut document,
        lamynus_core::gem_pave::closed_polygon(&[
            [2.0, 2.0, 0.0],
            [8.0, 2.0, 0.0],
            [8.0, 8.0, 0.0],
            [2.0, 8.0, 0.0],
        ])
        .expect("edge"),
    );
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller
        .select_objects(&[surface, attractor, edge])
        .expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    let session = controller.gem_pave_session().expect("session");
    let PaveKind::Stone(params) = &session.kind else {
        panic!("stone session");
    };
    assert!(params.attractor.is_some());
    assert_eq!(params.edge_curves.len(), 1);
    assert_eq!(params.start, PaveStart::Curve);
    assert_eq!(session.attractor_source, Some(attractor));
    assert_eq!(session.edge_sources, vec![edge]);
    assert!(session.preview_count() > 0);
    for station in &session.layout.as_ref().expect("layout").stations {
        let [x, y, _] = station.point;
        assert!(x > 2.0 && x < 8.0 && y > 2.0 && y < 8.0);
    }
    controller.submit("").expect("apply");
    let stored = feature(&controller, surface).expect("feature");
    assert_eq!(stored.attractor_source, Some(attractor));
    assert_eq!(stored.edge_sources, vec![edge]);
}

#[test]
fn pave_style_save_and_apply_restore_the_stone_parameters() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[surface]).expect("select");
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .expect("auto opens");
    controller.submit("spacing=2.6").expect("spacing");
    controller
        .gem_pave_save_style("Tight test")
        .expect("save style");
    assert!(
        controller
            .gem_pave_style_names()
            .iter()
            .any(|name| name == "Tight test")
    );
    controller.submit("spacing=1.2").expect("spacing");
    controller
        .gem_pave_apply_style("Tight test")
        .expect("apply style");
    let session = controller.gem_pave_session().expect("session");
    let PaveKind::Stone(params) = &session.kind else {
        panic!("stone session");
    };
    assert!((params.spacing_mm - 2.6).abs() < 1.0e-9);
    assert!(controller.gem_pave_apply_style("Classic Hex").is_ok());
    assert!(controller.gem_pave_apply_style("missing style").is_err());
}

#[test]
fn invalid_pave_style_recompute_keeps_prior_preview_and_parameters() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 30.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd).unwrap();
    controller.submit("minspacing=0.1").unwrap();
    controller.submit("spacing=0.1").unwrap();
    controller.gem_pave_save_style("Dense").unwrap();
    controller.submit("spacing=5").unwrap();
    controller.gem_pave_pick_surface(surface).unwrap();
    let before = controller.gem_pave_session().unwrap().clone();
    assert!(before.preview_count() > 0);
    assert!(controller.gem_pave_apply_style("Dense").is_err());
    let after = controller.gem_pave_session().unwrap();
    assert_eq!(after.kind, before.kind);
    assert_eq!(after.layout, before.layout);
    assert_eq!(after.style_name, before.style_name);
    assert_eq!(after.preview_count(), before.preview_count());
}

#[test]
fn sphere_handles_drag_radius_and_count_through_the_shared_builder_route() {
    let mut controller = Controller::new(base_document(), Limits::default()).expect("controller");
    controller.clear_selection();
    controller
        .dispatch(PaveTool::Sphere.command(), InvocationOrigin::Cmd)
        .expect("sphere opens");
    let handles = controller.builder_handles();
    assert_eq!(handles.len(), 2);
    let before = controller
        .gem_pave_session()
        .expect("session")
        .preview_count();
    let radius = handles
        .iter()
        .find(|handle| handle.field == "radius")
        .expect("radius handle");
    let step = radius.max - radius.value;
    controller
        .builder_adjust_field("radius", step)
        .expect("radius drag");
    let session = controller.gem_pave_session().expect("session");
    let PaveKind::Sphere(params) = &session.kind else {
        panic!("sphere session");
    };
    assert!((params.radius_mm - 100.0).abs() < 1.0e-9);
    controller
        .builder_adjust_field("count", 20.0)
        .expect("count drag");
    let session = controller.gem_pave_session().expect("session");
    let PaveKind::Sphere(params) = &session.kind else {
        panic!("sphere session");
    };
    assert_eq!(params.count, Some(140));
    assert!(session.preview_count() >= before);
}

#[test]
fn auto_pave_flip_inverts_normal_and_springs_undo_last_and_reset_restore_stones() {
    // 1. Auto Pave Flip inverts station surface normals (table <-> culet).
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller
        .dispatch(PaveTool::Auto.command(), InvocationOrigin::Cmd)
        .unwrap();
    let normal_up = controller
        .gem_pave_session()
        .unwrap()
        .layout
        .as_ref()
        .unwrap()
        .stations[0]
        .normal[2];
    controller.submit("Flip=On").unwrap();
    let normal_flipped = controller
        .gem_pave_session()
        .unwrap()
        .layout
        .as_ref()
        .unwrap()
        .stations[0]
        .normal[2];
    assert!(
        (normal_up + normal_flipped).abs() < 1e-6 && normal_up.abs() > 0.99,
        "expected Flip=On to invert surface normal: {normal_up} vs {normal_flipped}"
    );
    controller.gem_pave_cancel();

    // 2. Gem Springs Undo Last reverts interactive move/add/remove, and Reset reverts everything.
    let mut document = base_document();
    let surface = add_surface(&mut document, 12.0);
    let a = add_gem(&mut document, [3.0, 3.0, 0.0]);
    let b = add_gem(&mut document, [7.0, 3.0, 0.0]);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface, a, b]).unwrap();
    controller
        .dispatch(PaveTool::Springs.command(), InvocationOrigin::Cmd)
        .unwrap();
    assert!(!controller.gem_pave_session().unwrap().spring_can_undo());

    controller.gem_springs_move_to(a, [4.0, 5.0, 0.0]).unwrap();
    assert!(controller.gem_pave_session().unwrap().spring_can_undo());
    let added = controller.gem_springs_add_at([9.0, 9.0, 0.0]).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().gems.len(), 3);
    assert!(controller.gem_pave_session().unwrap().spring_added.contains(&added));

    // Undo Last removes the added stone while keeping the earlier move.
    controller.gem_springs_undo_last().unwrap();
    let session = controller.gem_pave_session().unwrap();
    assert_eq!(session.gems.len(), 2);
    assert!(!session.spring_added.contains(&added));
    assert!(session.spring_locked.contains(&a));

    // Remove b, then Reset should restore both initial stones, clear locks/removals, and clear undo stack.
    controller.gem_springs_remove(b).unwrap();
    assert_eq!(controller.gem_pave_session().unwrap().gems.len(), 1);
    controller.submit("Reset").unwrap();
    let reset = controller.gem_pave_session().unwrap();
    assert_eq!(reset.gems.len(), 2);
    assert!(reset.spring_locked.is_empty());
    assert!(reset.spring_removed.is_empty());
    assert!(reset.spring_added.is_empty());
    assert!(!reset.spring_can_undo());
    let pos_a = reset.springs.as_ref().unwrap()[0]
        .placement
        .point([0.0, 0.0, 0.0])
        .unwrap();
    assert!((pos_a[0] - 3.0).abs() < 1e-6 && (pos_a[1] - 3.0).abs() < 1e-6);
}

#[test]
fn manual_pave_supports_multi_size_list_and_start_point_pick() {
    let mut document = base_document();
    let surface = add_surface(&mut document, 14.0);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[surface]).unwrap();
    controller
        .dispatch(PaveTool::Manual.command(), InvocationOrigin::Cmd)
        .unwrap();
    // Pick a custom start point on the surface.
    controller.gem_pave_request_start_point().unwrap();
    assert!(controller.gem_pave_needs_start_point());
    controller.gem_pave_pick_start_point([4.0, 4.0, 0.0]).unwrap();
    assert!(!controller.gem_pave_needs_start_point());
    // Configure two distinct gem sizes (2.0 mm × 3, then 1.2 mm × 4).
    {
        let session = controller.gem_pave_session_mut().unwrap();
        session.manual_sizes = vec![
            lamynus_app::session::gem_pave::ManualPaveSizeEntry { size_mm: 2.0, quantity: Some(3) },
            lamynus_app::session::gem_pave::ManualPaveSizeEntry { size_mm: 1.2, quantity: Some(4) },
        ];
    }
    let cloned = controller.gem_pave_session().unwrap().clone();
    controller.gem_pave_set(cloned).unwrap();
    let layout = controller
        .gem_pave_session()
        .unwrap()
        .layout
        .as_ref()
        .unwrap();
    assert_eq!(layout.stations.len(), 7);
    assert!((layout.stations[0].spec.length_mm - 2.0).abs() < 1e-5);
    assert!((layout.stations[2].spec.length_mm - 2.0).abs() < 1e-5);
    assert!((layout.stations[3].spec.length_mm - 1.2).abs() < 1e-5);
    assert!((layout.stations[6].spec.length_mm - 1.2).abs() < 1e-5);
    controller.gem_pave_apply().unwrap();
    assert_eq!(gem_count(&controller), 7);
    controller.undo().unwrap();
    assert_eq!(gem_count(&controller), 0);
}

#[cfg(feature = "test-fixtures")]
#[test]
fn manual_pave_add_gems_clicks_multiple_loader_sizes_in_one_popup() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    let ctx = egui::Context::default();
    let mut document = base_document();
    let surface = add_surface(&mut document, 16.);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[surface]).unwrap();
    app.controller.dispatch(PaveTool::Manual.command(), InvocationOrigin::Menu).unwrap();
    let mut frame = |events| {
        let mut output = ctx.run_ui(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 900.))),
            events, focused: true, ..Default::default()
        }, |ui| {
            ui.set_width(280.);
            app.test_gem_pave_panel_ui(ui);
        });
        output.textures_delta.clear();
    };
    for _ in 0..3 { frame(vec![]); }
    let mut click = |id| {
        let pos = ctx.data(|d| d.get_temp::<egui::Rect>(id)).expect("visible picker control").center();
        frame(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(vec![egui::Event::PointerButton { pos, pressed, button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE }]);
        }
        for _ in 0..3 { frame(vec![]); }
    };
    click(egui::Id::new("pave-add-gems-hit"));
    for index in [2usize, 5] { click(egui::Id::new(("gem-dial-test-hit", index))); }
    let session = app.controller.gem_pave_session().unwrap();
    assert_eq!(session.manual_sizes.len(), 2);
    assert_eq!(session.quantity, Some(2));
    for (entry, diameter) in session.manual_sizes.iter().zip([1.2, 1.5]) {
        assert!((entry.size_mm - diameter).abs() < 1e-8);
        assert_eq!(entry.quantity, Some(1));
    }
    let layout = session.layout.as_ref().unwrap();
    assert_eq!(layout.stations.len(), 2);
    assert_eq!(layout.stations[0].spec.length_mm, session.manual_sizes[0].size_mm);
    assert_eq!(layout.stations[1].spec.length_mm, session.manual_sizes[1].size_mm);
}
