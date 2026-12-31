// SPDX-License-Identifier: LGPL-2.1-or-later
//! Acceptance tests for the pavé/azure/prong/sphere/springs owner (`LAMYNUS-L2-04-12`).

use lamynus_core::{
    Error,
    budget::Limits,
    gem::{GemId, GemInstance, GemSpec},
    gem_pave::{
        AzureParams, MAX_PAVE_GEMS, PaveFeature, PaveParams, PavePattern, PavePreview, PaveStart,
        PaveStyle, PaveStyleFile, PaveStyleLibrary, ProngKind, ProngParams, RemovalPattern,
        SphereParams, SpringParams, closed_polygon, pave_azures, pave_framework, pave_prongs,
        pave_sphere, pave_surface, refresh_pave_layout, spring_relax, spring_relax_with_locks,
    },
    geometry::Transform,
    identity::ObjectId,
    surface_kernel,
};

fn plane(size: f64) -> lamynus_core::geometry::NurbsSurface {
    surface_kernel::plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        size,
        size,
        &Limits::default(),
    )
    .unwrap()
}

fn gem(size: f64) -> GemSpec {
    GemSpec::round(size, size * 0.65).unwrap()
}

#[test]
fn pave_does_not_duplicate_the_closed_surface_seam_station() {
    let limits = Limits::default();
    let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
    let d = surface_kernel::derivatives(&surface, 0., 0.5, &limits).unwrap();
    let mut params = PaveParams::new(gem(1.)).unwrap();
    params.pattern = PavePattern::Square;
    params.start_uv = [0.,0.5];
    params.relax_iterations = 0;
    for fraction in [1.0, 1.0 - 1e-14] {
        params.spacing_mm = d.du.iter().map(|v| v*v).sum::<f64>().sqrt() * fraction;
        let layout = pave_surface(&surface, &params, &limits).unwrap();
        assert_eq!(layout.stations.len(), 1, "u=0 and near u=1 represent the same station");
    }
}

#[test]
fn pave_does_not_merge_distinct_near_seam_source_points() {
    let limits = Limits::default();
    let mut surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
    for knot in &mut surface.knots[0] { *knot += 1_000_000.; }
    for bound in &mut surface.domain[0] { *bound += 1_000_000.; }
    let d = surface_kernel::derivatives(&surface, 1_000_000., 0.5, &limits).unwrap();
    let mut params = PaveParams::new(gem(1.)).unwrap();
    params.spacing_mm = d.du.iter().map(|v| v*v).sum::<f64>().sqrt() * (1.0 - 1e-8);
    params.pattern = PavePattern::Square;
    params.start_uv = [1_000_000.,0.5];
    params.relax_iterations = 0;
    let layout = pave_surface(&surface, &params, &limits).unwrap();
    assert_eq!(layout.stations.len(), 2, "numerically near UV seam but distinct in world space");
}

#[test]
fn pave_closed_seam_is_not_a_surface_border_for_margin_or_taper() {
    let limits = Limits::default();
    let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
    for pattern in [PavePattern::Hex, PavePattern::HexReverse] {
        let mut params = PaveParams::new(gem(1.)).unwrap();
        params.pattern = pattern;
        params.spacing_mm = 30.;
        params.margin_mm = 0.3;
        params.relax_iterations = 0;
        params.taper = 0.4;
        params.start_uv = [0.99,0.5];
        let near_seam = pave_surface(&surface, &params, &limits).unwrap();
        params.start_uv = [0.5,0.5];
        let away = pave_surface(&surface, &params, &limits).unwrap();
        assert_eq!(near_seam.stations.len(), 1);
        assert_eq!(away.stations.len(), 1);
        assert!((near_seam.stations[0].spec.length_mm - away.stations[0].spec.length_mm).abs() < 1e-8,
            "seam incorrectly changes stone size for {pattern:?}");
        params.start_uv = [0.5,0.01];
        assert!(pave_surface(&surface, &params, &limits).is_err(), "the cylinder end remains a real border");
    }
}

#[test]
fn pave_relax_separates_stations_across_closed_cylinder_seam() {
    let limits = Limits::default();
    let surface = surface_kernel::cylinder([0.;3], [1.,0.,0.], [0.,1.,0.], 3., 8., &limits).unwrap();
    let mut params = PaveParams::new(gem(0.5)).unwrap();
    params.spacing_mm = 30.;
    params.min_spacing_mm = 1.;
    params.margin_mm = 0.;
    let distance = |layout: &lamynus_core::gem_pave::PaveLayout| (0..3)
        .map(|i| (layout.stations[0].point[i]-layout.stations[1].point[i]).powi(2)).sum::<f64>().sqrt();
    for start in [0.99, 0.001] {
        params.start_uv = [start,0.5];
        params.seeds = vec![[0.01,0.5]];
        params.relax_iterations = 0;
        let before = pave_surface(&surface, &params, &limits).unwrap();
        assert_eq!(before.stations.len(), 2);
        params.relax_iterations = 1;
        let after = pave_surface(&surface, &params, &limits).unwrap();
        assert_eq!(after.stations.len(), 2);
        assert!(distance(&after) > distance(&before) + 1e-5, "before={} after={}", distance(&before), distance(&after));
        assert!(after.stations.iter().any(|s| s.uv == [0.01,0.5]));
        assert!(after.stations.iter().all(|s| (0.0..=1.0).contains(&s.uv[0])));
    }
}

#[test]
fn pave_relax_separates_nearby_seed_centres() {
    let surface = plane(10.);
    let mut params = PaveParams::new(gem(1.)).unwrap();
    params.spacing_mm = 20.;
    params.min_spacing_mm = 1.;
    params.start_uv = [0.5, 0.5];
    params.margin_mm = 0.;
    params.relax_iterations = 1;
    for (seed, initial) in [(0.56, 0.6), (0.5, 0.)] {
        params.seeds = vec![[seed, 0.5]];
        let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
        assert_eq!(layout.stations.len(), 2);
        assert!(layout.stations.iter().any(|station| station.uv == [seed, 0.5]));
        let a = layout.stations[0].point;
        let b = layout.stations[1].point;
        let distance = (0..3).map(|i| (a[i]-b[i]).powi(2)).sum::<f64>().sqrt();
        assert!(distance > initial + 1e-8, "relaxation failed to separate centres: {distance}");
    }
}

fn center(gem: &GemInstance) -> [f64; 3] {
    [
        gem.placement.0[0][3],
        gem.placement.0[1][3],
        gem.placement.0[2][3],
    ]
}

#[test]
fn auto_pave_fills_a_plane_and_respects_the_region() {
    let surface = plane(20.0);
    let mut params = PaveParams::new(gem(1.5)).unwrap();
    params.spacing_mm = 2.0;
    params.margin_mm = 0.5;
    params.relax_iterations = 6;
    let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
    assert!(layout.stations.len() >= 30);
    assert_eq!(layout.instances().len(), layout.stations.len());
    assert!(layout.stations.iter().all(|station| {
        let [x, y, z] = station.point;
        x > 0.0 && x < 20.0 && y > 0.0 && y < 20.0 && z.abs() < 1.0e-9
    }));
    assert!(layout.stations.iter().all(|station| {
        station.spec.length_mm >= params.min_size_mm && station.spec.length_mm <= params.max_size_mm
    }));
}

#[test]
fn every_pattern_is_distinct_and_never_empty() {
    let surface = plane(14.0);
    let mut params = PaveParams::new(gem(1.2)).unwrap();
    params.margin_mm = 0.0;
    params.relax_iterations = 0;
    let mut signatures = std::collections::BTreeSet::new();
    for pattern in [
        PavePattern::Hex,
        PavePattern::Square,
        PavePattern::Tri,
        PavePattern::HexPent,
        PavePattern::AllDirections,
        PavePattern::HexReverse,
    ] {
        params.pattern = pattern;
        let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
        assert!(!layout.stations.is_empty(), "{pattern:?}");
        signatures.insert((
            layout.stations.len(),
            (layout.stations[0].point[0] * 1000.0).round() as i64,
        ));
    }
    assert!(signatures.len() >= 4);
}

#[test]
fn angle_rotates_the_lattice_and_bad_parameters_are_refused() {
    let surface = plane(12.0);
    let mut params = PaveParams::new(gem(1.0)).unwrap();
    params.margin_mm = 0.0;
    params.relax_iterations = 0;
    let straight = pave_surface(&surface, &params, &Limits::default()).unwrap();
    params.angle_deg = 30.0;
    let turned = pave_surface(&surface, &params, &Limits::default()).unwrap();
    assert_ne!(straight.stations[0].uv, turned.stations[0].uv);
    params.flip = true;
    assert!(pave_surface(&surface, &params, &Limits::default()).is_ok());
    params.min_spacing_mm = params.spacing_mm + 1.0;
    assert!(pave_surface(&surface, &params, &Limits::default()).is_err());
    params.min_spacing_mm = 0.1;
    params.start_uv = [99.0, 99.0];
    assert!(pave_surface(&surface, &params, &Limits::default()).is_err());
}

#[test]
fn seeds_and_start_options_are_recorded() {
    let surface = plane(10.0);
    let mut params = PaveParams::new(gem(1.0)).unwrap();
    params.margin_mm = 0.0;
    params.seeds = vec![[0.2, 0.2], [0.8, 0.8]];
    params.start = PaveStart::SeedGems;
    let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
    assert!(
        layout
            .stations
            .iter()
            .any(|station| station.uv == [0.2, 0.2])
    );
    assert_eq!(params.start, PaveStart::SeedGems);
}

#[test]
fn azure_round_and_hex_profiles_are_closed_and_ordered() {
    let gems = vec![
        GemInstance::at(gem(2.0), [0.0, 0.0, 0.0]).unwrap(),
        GemInstance::at(gem(2.0), [2.8, 0.0, 0.0]).unwrap(),
    ];
    let mut params = AzureParams::new().unwrap();
    let plan = pave_azures(&gems, &params).unwrap();
    assert_eq!(plan.azures.len(), 2);
    for azure in &plan.azures {
        assert_eq!(azure.top.len(), 48);
        assert_eq!(azure.top.len(), azure.seat.len());
        assert_eq!(azure.bottom.len(), 48);
    }
    params.hexagonal = true;
    params.seat_angle_deg = 0.0;
    let hex = pave_azures(&gems, &params).unwrap();
    assert_eq!(hex.azures[0].top.len(), 6);
    params.seat_angle_deg = 45.0;
    let steep = pave_azures(&gems, &params).unwrap();
    let radius = |points: &[[f64; 3]]| {
        points
            .iter()
            .map(|point| point[0].hypot(point[1]))
            .fold(0.0_f64, f64::max)
    };
    assert!(radius(&steep.azures[0].seat) < radius(&hex.azures[0].seat));
    assert!((radius(&steep.azures[0].bottom) - radius(&hex.azures[0].bottom)).abs() < 1e-9);
    assert!((radius(&hex.azures[0].bottom) - 0.5).abs() < 1e-9);
    assert!((radius(&hex.azures[0].through) - 0.75).abs() < 1e-9);
    params.azure_size_percent = 70.;
    params.through_hole_percent = 50.;
    params.azure_depth_mm = 0.7;
    let edited = pave_azures(&gems, &params).unwrap();
    assert!((radius(&edited.azures[0].bottom) - 0.7).abs() < 1e-9);
    assert!((radius(&edited.azures[0].through) - 0.5).abs() < 1e-9);
    assert!((edited.azures[0].through[0][2] + 0.7).abs() < 1e-9);
}

#[test]
fn azure_angle_rotates_all_profiles_in_the_gem_frame() {
    let mut stone = GemInstance::at(gem(2.0), [3.0, 4.0, 5.0]).unwrap();
    stone.placement = Transform([[0.0, 0.0, 1.0, 3.0], [1.0, 0.0, 0.0, 4.0],
        [0.0, 1.0, 0.0, 5.0], [0.0, 0.0, 0.0, 1.0]]);
    let mut params = AzureParams::new().unwrap();
    params.hexagonal = true;
    let before = pave_azures(&[stone.clone()], &params).unwrap().azures.remove(0);
    params.angle_deg = 30.0;
    let after = pave_azures(&[stone], &params).unwrap().azures.remove(0);
    for (a, b) in [(&before.top, &after.top), (&before.through, &after.through),
                   (&before.bottom, &after.bottom), (&before.seat, &after.seat)] {
        let (cos, sin) = (30_f64.to_radians().cos(), 30_f64.to_radians().sin());
        for (p, q) in a.iter().zip(b) {
            assert!((q[0] - p[0]).abs() < 1e-10);
            assert!((q[1] - (4.0 + (p[1] - 4.0) * cos - (p[2] - 5.0) * sin)).abs() < 1e-10);
            assert!((q[2] - (5.0 + (p[1] - 4.0) * sin + (p[2] - 5.0) * cos)).abs() < 1e-10);
        }
    }
}

#[test]
fn azure_zero_bottom_size_has_one_closed_apex() {
    let gem = GemInstance::at(gem(2.), [1., 2., 0.]).unwrap();
    let mut params = AzureParams::new().unwrap();
    params.azure_size_percent = 0.;
    for hexagonal in [false, true] {
        params.hexagonal = hexagonal;
        let plan = pave_azures(&[gem.clone()], &params).unwrap();
        let profile = &plan.azures[0];
        let body = lamynus_core::gem_pave::pave_azure_body(profile, &gem).unwrap();
        lamynus_core::settings::inspect_oriented_solid(&body).unwrap();
        let bottom = profile.bottom[0];
        assert_eq!(body.vertices.iter().filter(|p| **p == bottom).count(), 1);
    }
}

#[test]
fn prongs_cover_shared_center_and_unshared_cases() {
    let gems = vec![
        GemInstance::at(gem(2.0), [0.0, 0.0, 0.0]).unwrap(),
        GemInstance::at(gem(2.0), [1.8, 0.0, 0.0]).unwrap(),
        GemInstance::at(gem(2.0), [0.9, 1.55, 0.0]).unwrap(),
    ];
    let plan = pave_prongs(&gems, &ProngParams::new().unwrap()).unwrap();
    assert!(
        plan.prongs
            .iter()
            .any(|prong| prong.kind == ProngKind::Shared)
    );
    assert!(
        plan.prongs
            .iter()
            .any(|prong| prong.kind == ProngKind::Center)
    );
    assert!(
        plan.prongs
            .iter()
            .any(|prong| prong.kind == ProngKind::Unshared)
    );
    assert!(plan.prongs.iter().all(|prong| !prong.gems.is_empty()));
}

#[test]
fn shared_prong_is_between_the_facing_edges_of_unequal_round_gems() {
    let a = GemInstance::at(gem(4.), [0., 0., 0.]).unwrap();
    let b = GemInstance::at(gem(2.), [3.1, 0., 0.]).unwrap();
    let params = ProngParams::new().unwrap();
    for stones in [[a.clone(), b.clone()], [b.clone(), a.clone()]] {
        let plan = pave_prongs(&stones, &params).unwrap();
        let shared = plan.prongs.iter().find(|p| p.kind == ProngKind::Shared).unwrap();
        assert!((shared.position[0] - 2.05).abs() < 1e-10);
        assert!(shared.position[1].abs() < 1e-10);
    }
    let coincident = [a.clone(), GemInstance::at(gem(2.), [0., 0., 0.]).unwrap()];
    assert!(pave_prongs(&coincident, &params).is_err());
}

#[test]
fn outer_prongs_remain_in_sectors_clear_of_the_neighbor() {
    let gems = [GemInstance::at(gem(2.), [0., 0., 0.]).unwrap(),
        GemInstance::at(gem(2.), [2.1, 0., 0.]).unwrap()];
    let params = ProngParams::new().unwrap();
    let plan = pave_prongs(&gems, &params).unwrap();
    assert_eq!(plan.prongs.iter().filter(|p| p.kind == ProngKind::Shared).count(), 1);
    let outer: Vec<_> = plan.prongs.iter().filter(|p| p.kind == ProngKind::Unshared).collect();
    assert_eq!(outer.len(), 10);
    assert!(outer.iter().any(|p| (p.position[0] - 0.5).abs() < 1e-8 && p.position[1] > 0.8));
    for p in outer {
        let distances = [p.position[0].hypot(p.position[1]), (p.position[0] - 2.1).hypot(p.position[1])];
        assert!(distances.iter().all(|d| *d > 1.0 + p.base_radius_mm - 1e-8 || (*d - 1.0).abs() < 1e-8));
    }
}

#[test]
fn outer_prongs_also_avoid_gems_outside_the_shared_contact_graph() {
    let gems = [GemInstance::at(gem(2.), [0., 0., 0.]).unwrap(),
        GemInstance::at(gem(2.), [2.25, 0., 0.]).unwrap()];
    let plan = pave_prongs(&gems, &ProngParams::new().unwrap()).unwrap();
    assert!(plan.prongs.iter().all(|p| p.kind != ProngKind::Shared));
    let outer: Vec<_> = plan.prongs.iter().filter(|p| p.kind == ProngKind::Unshared).collect();
    assert_eq!(outer.len(), 10);
    assert!(!outer.iter().any(|p| (p.position[0] - 1.).abs() < 1e-8 && p.position[1].abs() < 1e-8));
}

#[test]
fn shared_prong_uses_both_gem_axes_and_rejects_opposed_axes() {
    let a = GemInstance::at(gem(2.), [0., 0., 0.]).unwrap();
    let mut b = GemInstance::at(gem(2.), [2.05, 0., 0.]).unwrap();
    let (sin, cos) = 30_f64.to_radians().sin_cos();
    b.placement = Transform([[1., 0., 0., 2.05], [0., cos, -sin, 0.],
        [0., sin, cos, 0.], [0., 0., 0., 1.]]);
    let params = ProngParams::new().unwrap();
    let normal = |stones: &[GemInstance]| pave_prongs(stones, &params).unwrap().prongs.into_iter()
        .find(|p| p.kind == ProngKind::Shared).unwrap().normal;
    let n = normal(&[a.clone(), b.clone()]);
    let reversed = normal(&[b.clone(), a.clone()]);
    assert!((n[1] + 15_f64.to_radians().sin()).abs() < 1e-9);
    assert!((n[2] - 15_f64.to_radians().cos()).abs() < 1e-9);
    assert!((0..3).all(|i| (n[i] - reversed[i]).abs() < 1e-9));
    b.placement = Transform([[1., 0., 0., 2.05], [0., -1., 0., 0.],
        [0., 0., -1., 0.], [0., 0., 0., 1.]]);
    assert!(pave_prongs(&[a, b], &params).is_err());
}

#[test]
fn prong_sites_follow_rotated_oval_girdle() {
    let mut spec = gem(2.);
    spec.shape = lamynus_core::gem::GemShape::Oval;
    spec.length_mm = 4.;
    let mut oval = GemInstance::at(spec, [0., 0., 0.]).unwrap();
    oval.placement = Transform([[0., -1., 0., 0.], [1., 0., 0., 0.],
        [0., 0., 1., 0.], [0., 0., 0., 1.]]);
    let params = ProngParams::new().unwrap();
    let single = pave_prongs(&[oval.clone()], &params).unwrap();
    assert!(single.prongs.iter().any(|p| p.position[0].abs() < 1e-9 && (p.position[1] - 2.).abs() < 1e-9));
    let round = GemInstance::at(gem(2.), [2.1, 0., 0.]).unwrap();
    let plan = pave_prongs(&[oval, round], &params).unwrap();
    let shared = plan.prongs.iter().find(|p| p.kind == ProngKind::Shared).unwrap();
    assert!((shared.position[0] - 1.05).abs() < 1e-9);
}

#[test]
fn center_prong_has_equal_clearance_from_three_unequal_round_girdles() {
    let positions = [[0., 0., 0.], [3., 0., 0.], [7. / 3., 32_f64.sqrt() / 3., 0.]];
    let gems = [GemInstance::at(gem(4.), positions[0]).unwrap(),
        GemInstance::at(gem(2.), positions[1]).unwrap(),
        GemInstance::at(gem(2.), positions[2]).unwrap()];
    let params = ProngParams::new().unwrap();
    let position = |stones: &[GemInstance]| {
        pave_prongs(stones, &params).unwrap().prongs.into_iter()
            .find(|p| p.kind == ProngKind::Center).unwrap().position
    };
    let p = position(&gems);
    let clearance = |center: [f64; 3], radius: f64| {
        (p[0] - center[0]).hypot(p[1] - center[1]) - radius
    };
    let values = [clearance(positions[0], 2.), clearance(positions[1], 1.), clearance(positions[2], 1.)];
    assert!((values[0] - values[1]).abs() < 1e-9);
    assert!((values[0] - values[2]).abs() < 1e-9);
    let reversed = position(&[gems[2].clone(), gems[1].clone(), gems[0].clone()]);
    assert!((p[0] - reversed[0]).hypot(p[1] - reversed[1]) < 1e-9);
}

#[test]
fn center_prong_diameter_respects_maximum_for_large_stones() {
    let stones = [GemInstance::at(gem(10.), [0., 0., 0.]).unwrap(),
        GemInstance::at(gem(10.), [9., 0., 0.]).unwrap(),
        GemInstance::at(gem(10.), [4.5, 7.794228634, 0.]).unwrap()];
    let params = ProngParams::new().unwrap();
    let plan = pave_prongs(&stones, &params).unwrap();
    let center = plan.prongs.iter().find(|p| p.kind == ProngKind::Center).unwrap();
    assert!(center.base_radius_mm * 2. <= params.center_max_mm * params.scale + 1e-10);
}

#[test]
fn sphere_layout_uses_count_removal_and_radius() {
    let mut params = SphereParams::new(gem(1.0)).unwrap();
    params.count = Some(60);
    params.relax_amount = 3;
    let gems = pave_sphere(&params).unwrap();
    assert_eq!(gems.len(), 60);
    assert!(gems.iter().all(|gem| {
        let p = center(gem);
        (p[0].powi(2) + p[1].powi(2) + p[2].powi(2)).sqrt() - params.radius_mm < 1.0e-6
    }));
    params.removal = RemovalPattern::PatternB;
    assert!(pave_sphere(&params).unwrap().len() < 60);
    params.radius_mm = 0.1;
    assert!(pave_sphere(&params).is_err());
}

#[test]
fn springs_keep_locked_frames_and_move_their_unlocked_neighbours() {
    let surface = plane(12.0);
    let gems = vec![GemInstance::at(gem(1.0), [3., 3., 0.]).unwrap(),
        GemInstance::at(gem(1.0), [3.5, 3., 0.]).unwrap()];
    let params = SpringParams::new().unwrap();
    let limits = Limits::default();
    let result = spring_relax_with_locks(&surface, &gems, &params, &[true, false], &limits).unwrap();
    assert_eq!(result[0].placement, gems[0].placement);
    assert!(result[1].placement.0[0][3] > 4.5);
    let both = spring_relax_with_locks(&surface, &gems, &params, &[true, true], &limits).unwrap();
    assert_eq!(both[0].placement, gems[0].placement);
    assert_eq!(both[1].placement, gems[1].placement);
    assert!(spring_relax_with_locks(&surface, &gems, &params, &[true], &limits).is_err());
    let coincident = vec![gems[0].clone(), gems[0].clone()];
    let separated = spring_relax_with_locks(&surface, &coincident, &params, &[true, false], &limits).unwrap();
    assert_eq!(separated[0].placement, coincident[0].placement);
    assert!((separated[1].placement.0[0][3] - coincident[1].placement.0[0][3]).abs() > 1.5);
}

#[test]
fn springs_relax_overlaps_and_refuse_empty_input() {
    let surface = plane(12.0);
    let gems = vec![
        GemInstance::at(gem(1.0), [2.0, 2.0, 0.0]).unwrap(),
        GemInstance::at(gem(1.0), [2.15, 2.0, 0.0]).unwrap(),
        GemInstance::at(gem(1.0), [2.1, 2.1, 0.0]).unwrap(),
    ];
    let params = SpringParams::new().unwrap();
    let relaxed = spring_relax(&surface, &gems, &params, &Limits::default()).unwrap();
    assert_eq!(relaxed.len(), 3);
    for a in 0..3 {
        for b in (a + 1)..3 {
            let delta = [
                center(&relaxed[a])[0] - center(&relaxed[b])[0],
                center(&relaxed[a])[1] - center(&relaxed[b])[1],
            ];
            assert!(delta[0].hypot(delta[1]) > 1.0);
        }
    }
    assert!(spring_relax(&surface, &[], &params, &Limits::default()).is_err());
}

#[test]
fn feature_roundtrip_and_refresh_preserve_ids() {
    let surface = plane(10.0);
    let mut params = PaveParams::new(gem(1.0)).unwrap();
    params.margin_mm = 0.0;
    let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
    let mut feature = PaveFeature::new(ObjectId::new(), params);
    feature.gems = layout.stations.iter().map(|_| GemId::new()).collect();
    feature.uvs = layout.stations.iter().map(|station| station.uv).collect();
    let extension = feature.to_extension().unwrap();
    assert_eq!(PaveFeature::from_extension(&extension).unwrap(), feature);
    let refresh = refresh_pave_layout(&surface, &feature, &Limits::default()).unwrap();
    assert_eq!(refresh.stations.len(), feature.gems.len());
    assert_eq!(refresh.stations[0].gem, Some(feature.gems[0]));
    let mut broken = feature.clone();
    broken.uvs.pop();
    assert!(broken.to_json().is_err());
}

#[test]
fn pave_frame_reorients_without_losing_its_surface_basis() {
    use lamynus_core::{gem_pave::PaveGemFrame, geometry::Transform};
    let base = Transform([[0., -1., 0., 3.], [1., 0., 0., 4.], [0., 0., 1., 5.], [0., 0., 0., 1.]]);
    let local = Transform::translation([0.2, 0.4, 0.1]);
    let before = base.compose(local).unwrap();
    let after = Transform([[1., 0., 0., before.0[0][3]], [0., 0., -1., before.0[1][3]],
        [0., 1., 0., before.0[2][3]], [0., 0., 0., 1.]]);
    let frame = PaveGemFrame { surface: ObjectId::new(), local, recorded: before };
    let updated = frame.with_pose(before, after).unwrap();
    let reconstructed = base.compose(updated.local).unwrap();
    for i in 0..4 { for j in 0..4 { assert!((reconstructed.0[i][j] - after.0[i][j]).abs() < 1e-10); } }
    assert_eq!(updated.recorded, after);
    assert_eq!(PaveGemFrame::from_extension(&updated.to_extension().unwrap()).unwrap(), updated);
    let restored = updated.with_pose(after, before).unwrap();
    for i in 0..4 { for j in 0..4 { assert!((restored.local.0[i][j] - local.0[i][j]).abs() < 1e-10); } }
    assert!(frame.with_pose(Transform::identity(), after).is_err());
    assert!(frame.with_pose(before, Transform::scale([2., 1., 1.]).unwrap()).is_err());
    let mirrored = Transform::scale([-1., 1., 1.]).unwrap();
    assert!(frame.with_pose(before, mirrored).is_err());
}

#[test]
fn pave_gem_frame_validates_identity_version_and_matrices() {
    use lamynus_core::{gem_pave::PaveGemFrame, geometry::Transform};
    let frame = PaveGemFrame { surface: ObjectId::new(), local: Transform::identity(), recorded: Transform::identity() };
    let mut extension = frame.to_extension().unwrap();
    assert_eq!(PaveGemFrame::from_extension(&extension).unwrap(), frame);
    extension.version = 2;
    assert!(PaveGemFrame::from_extension(&extension).is_err());
    let mut document = lamynus_core::model::Document::with_template_tolerance("frame");
    let mut entity = lamynus_core::model::Entity::new("surface", lamynus_core::geometry::Geometry::Surface(plane(5.)), None);
    entity.extensions.insert(lamynus_core::model::GEM_PAVE_FRAME_SLOT.to_owned(), extension);
    document.entities.insert(entity.id, entity);
    assert!(document.validate(&Limits::default()).is_err());
    let mut broken = frame.clone();
    broken.surface = ObjectId::nil();
    assert!(broken.to_extension().is_err());
    broken.surface = ObjectId::new();
    broken.local = Transform([[0.; 4]; 4]);
    assert!(broken.to_extension().is_err());
}

#[test]
fn framework_preview_is_bounded_and_polygons_close() {
    let surface = plane(8.0);
    let mut params = PaveParams::new(gem(1.0)).unwrap();
    params.margin_mm = 0.0;
    let layout = pave_surface(&surface, &params, &Limits::default()).unwrap();
    let edges = pave_framework(&layout);
    assert!(!edges.is_empty());
    assert!(edges.len() <= layout.stations.len() * 3);
    let points = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
    let curve = closed_polygon(&points).unwrap();
    assert!(matches!(curve, lamynus_core::geometry::Curve::Polycurve { .. }));
    assert!(PavePreview::Stones != PavePreview::Framework);
}

#[test]
fn budget_caps_are_explicit() {
    let surface = plane(200.0);
    let mut params = PaveParams::new(gem(0.5)).unwrap();
    params.spacing_mm = 0.2;
    params.min_spacing_mm = 0.1;
    params.margin_mm = 0.0;
    assert!(matches!(
        pave_surface(&surface, &params, &Limits::default()),
        Err(Error::Budget(_))
    ));
    let mut sphere = SphereParams::new(gem(1.0)).unwrap();
    sphere.count = Some(MAX_PAVE_GEMS + 1);
    assert!(matches!(pave_sphere(&sphere), Err(Error::Budget(_))));
}

#[test]
fn attractor_and_closed_edges_constrain_the_lattice() {
    let surface = plane(10.0);
    let mut params = PaveParams::new(gem(1.0)).unwrap();
    params.margin_mm = 0.0;
    params.relax_iterations = 0;
    let base = pave_surface(&surface, &params, &Limits::default()).unwrap();

    params.attractor = Some(lamynus_core::geometry::Curve::Line {
        start: [5.0, 0.0, 0.0],
        end: [5.0, 10.0, 0.0],
        domain: [0.0, 1.0],
    });
    params.start = PaveStart::Curve;
    params.attractor_strength = 1.0;
    params.attractor_radius_mm = 1.5;
    let attracted = pave_surface(&surface, &params, &Limits::default()).unwrap();
    assert!(attracted.stations.len() >= base.stations.len());
    assert!(attracted.stations.iter().any(|station| {
        let centre = station.point;
        (centre[0] - 5.0).abs() < 1.0 && centre[1] > 1.0 && centre[1] < 9.0
    }));

    let edge = closed_polygon(&[
        [2.0, 2.0, 0.0],
        [8.0, 2.0, 0.0],
        [8.0, 8.0, 0.0],
        [2.0, 8.0, 0.0],
    ])
    .unwrap();
    params.attractor = None;
    params.edge_curves = vec![edge];
    params.start = PaveStart::Edges;
    let clipped = pave_surface(&surface, &params, &Limits::default()).unwrap();
    assert!(!clipped.stations.is_empty());
    assert!(clipped.stations.iter().all(|station| {
        let [x, y, _] = station.point;
        x > 2.0 && x < 8.0 && y > 2.0 && y < 8.0
    }));

    params.edge_curves = vec![lamynus_core::geometry::Curve::Line {
        start: [1.0, 1.0, 0.0],
        end: [9.0, 9.0, 0.0],
        domain: [0.0, 1.0],
    }];
    assert!(pave_surface(&surface, &params, &Limits::default()).is_err());
}

#[test]
fn styles_roundtrip_and_reject_duplicate_names() {
    let mut params = PaveParams::new(gem(1.2)).unwrap();
    params.pattern = PavePattern::Square;
    params.angle_deg = 30.0;
    let style = PaveStyle::new("Shop square", params, Some(24)).unwrap();
    assert_eq!(style.quantity, Some(24));
    let file = PaveStyleFile::new(vec![style.clone()]).unwrap();
    let text = file.to_json().unwrap();
    assert_eq!(PaveStyleFile::from_json(&text).unwrap(), file);
    let path = std::env::temp_dir().join(format!("lamynus-pave-style-{}.json", std::process::id()));
    file.save(&path).unwrap();
    let loaded = PaveStyleFile::load(&path).unwrap();
    assert_eq!(loaded, file);
    let _ = std::fs::remove_file(path);

    let mut library = PaveStyleLibrary::builtin();
    assert!(library.get("Classic Hex").is_some());
    library.add_user(style).unwrap();
    assert!(
        library
            .add_user(
                PaveStyle::new("classic HEX", PaveParams::new(gem(1.0)).unwrap(), None).unwrap()
            )
            .is_err()
    );
    assert!(library.remove_user("shop square"));
    assert!(PaveStyleFile::from_json(r#"{"schema":"wrong","styles":[]}"#).is_err());
}
