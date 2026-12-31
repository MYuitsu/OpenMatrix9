// SPDX-License-Identifier: LGPL-2.1-or-later
//! Contract tests for gems on curves and surfaces (`LAMYNUS-L2-04-10`, L3-001..011).
//!
//! Every assertion runs against the public `lamynus_core::gem_placement` surface only, so the
//! evidence is about the owner contract and not about private helpers. The curve/surface
//! evaluators are the shared ones (`curve_ops`, `surface_kernel`), which is exactly the
//! parent-module exclusion rule: no second kernel inside the placement family.

use lamynus_core::{
    budget::Limits,
    curve_build::circle_through,
    curve_ops::arc_length,
    gem::GemSpec,
    gem_placement::{
        CurveParams, GemStation, LinkState, Orientation, PlacementLink, PlacementSource, SplopParams,
        SurfaceParams, count_on_curve, flow_placement, flow_surface_placement, follow_placement,
        place_gem_list_on_curve, place_gem_list_on_curve_with_taper, place_on_curve, place_on_curve_variable, place_on_curves, place_on_surface,
        profile_and_guides, splop_station, taper_specs,
    },
    geometry::{Curve, Geometry, NurbsSurface, Point3},
    identity::ObjectId,
    model::{
        Document, Entity, Extension, GEM_PLACEMENT_EXTENSION_SLOT, extension_slot_known,
    },
};

#[test]
fn splop_surface_morph_preserves_normal_height_and_reference_axes() {
    use lamynus_core::{budget::Limits, gem_placement::SplopSurfaceMorph, surface_kernel};
    let limits = Limits::default();
    let surface = surface_kernel::plane([0., 0., 5.], [1., 0., 0.], [0., 1., 0.], 100., 100., &limits).unwrap();
    let morph = SplopSurfaceMorph::new(&surface, [0.5, 0.5], [0., 1., 0.], [-1., 0., 0.], 2., 0.5, &limits).unwrap();
    let point = morph.point([1., 2., 3.]).unwrap();
    for (actual, expected) in point.into_iter().zip([46., 52., 11.5]) { assert!((actual - expected).abs() < 1e-8); }
    assert!(morph.point([100., 0., 0.]).is_err());
    assert!(SplopSurfaceMorph::new(&surface, [0.5, 0.5], [1., 0., 0.], [1., 0., 0.], 1., 0., &limits).is_err());
}

fn close(a: Point3, b: Point3, tolerance: f64) -> bool {
    (0..3).all(|axis| (a[axis] - b[axis]).abs() <= tolerance)
}

#[test]
fn custom_profile_taper_scales_the_real_girdle_and_row_clearance() {
    use lamynus_core::gem::{CustomGemParams, GemCut, girdle_outline};
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let outline = [[0., 0.], [6., 0.], [6., 4.], [0., 4.]];
    let start = GemSpec::from_profile(&outline, GemCut::Gem, &CustomGemParams::default()).unwrap();
    let end = start.clone().set_girdle_mm(3., 2.).unwrap();
    let specs = taper_specs(&start, &end, 3).unwrap();
    let dimensions = |spec: &GemSpec| {
        let points = girdle_outline(spec).unwrap();
        let span = |axis| points.iter().map(|p| p[axis]).fold((f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), x| (lo.min(x), hi.max(x)));
        let (xmin, xmax) = span(0);
        let (ymin, ymax) = span(1);
        [xmax - xmin, ymax - ymin]
    };
    for (spec, expected) in specs.iter().zip([[6., 4.], [4.5, 3.], [3., 2.]]) {
        let actual = dimensions(spec);
        assert!((actual[0] - expected[0]).abs() < 1e-9);
        assert!((actual[1] - expected[1]).abs() < 1e-9);
    }
    let plan = fit_gem_row(&line([0., 0., 0.], [22., 0., 0.]), &start, Some(&end),
        &CurveParams::spacing(1.), 0.2, RowFit::Spacing, false, &Limits::default()).unwrap();
    for pair in plan.stations.windows(2) {
        let separation = pair[1].arc_length_mm - pair[0].arc_length_mm;
        let gap = separation - (dimensions(&pair[0].spec)[0] + dimensions(&pair[1].spec)[0]) * 0.5;
        assert!(gap >= 0.2 - 1e-8, "gap {gap}");
    }
}

fn line(a: Point3, b: Point3) -> Curve {
    let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
    Curve::Line {
        start: a,
        end: b,
        domain: [0.0, length],
    }
}

fn round_gem(diameter: f64, depth: f64) -> GemSpec {
    GemSpec::round(diameter, depth).unwrap()
}

fn plane_z(z: f64) -> NurbsSurface {
    let limits = Limits::default();
    lamynus_core::surface_kernel::plane([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 100.0, 100.0, &limits)
        .unwrap()
}

#[test]
fn fitted_closed_circle_uses_chord_clearance_for_round_stones() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let spec = round_gem(3.0, 2.);
    let params = CurveParams::spacing(1.);
    let gap = 0.1;
    for fit in [RowFit::Spacing, RowFit::Fixed, RowFit::SizeGems] {
        let plan = fit_gem_row(&curve, &spec, None, &params, gap, fit, false, &Limits::default()).unwrap();
        assert_eq!(plan.count(), 5, "six stones would intersect across their chord");
        for index in 0..plan.count() {
            let a = &plan.stations[index];
            let b = &plan.stations[(index + 1) % plan.count()];
            let distance = (0..3).map(|axis| (a.point[axis] - b.point[axis]).powi(2)).sum::<f64>().sqrt();
            let clearance = distance - (a.spec.length_mm + b.spec.length_mm) * 0.5;
            assert!(clearance >= gap - 1e-7, "{fit:?}: clearance {clearance}");
            if fit == RowFit::SizeGems || (fit == RowFit::Fixed && index + 1 < plan.count()) {
                assert!((clearance - gap).abs() < 1e-7, "{fit:?}: clearance {clearance}");
            }
        }
    }
}

#[test]
fn fitted_partial_circle_uses_chord_clearance_for_round_stones() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let start = 2.0;
    let end = start + 3.0 * std::f64::consts::PI;
    let params = CurveParams::spacing(1.).with_range(start, Some(end));
    for fit in [RowFit::Spacing, RowFit::Fixed, RowFit::SizeGems] {
        let plan = fit_gem_row(&curve, &round_gem(3., 2.), None, &params, 0.1, fit, false, &Limits::default()).unwrap();
        assert_eq!(plan.count(), 3, "four stones have insufficient chord clearance");
        for pair in plan.stations.windows(2) {
            let distance = (0..3).map(|i| (pair[0].point[i] - pair[1].point[i]).powi(2)).sum::<f64>().sqrt();
            let clearance = distance - (pair[0].spec.length_mm + pair[1].spec.length_mm) * 0.5;
            assert!(clearance >= 0.1 - 1e-7, "{fit:?}: clearance {clearance}");
            if fit != RowFit::Spacing { assert!((clearance - 0.1).abs() < 1e-7); }
        }
        if fit == RowFit::Fixed {
            assert!((plan.stations[0].arc_length_mm - start - (end - plan.stations[2].arc_length_mm)).abs() < 1e-7);
        } else {
            assert!((plan.stations[0].arc_length_mm - start).abs() < 1e-7);
            assert!((plan.stations[2].arc_length_mm - end).abs() < 1e-7);
        }
    }
}

#[test]
fn fitted_circular_arc_uses_chord_clearance_for_round_stones() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [10., 11.], angle_domain: Some([0.4, 0.4 + std::f64::consts::PI]) };
    for fit in [RowFit::Spacing, RowFit::Fixed, RowFit::SizeGems] {
        let plan = fit_gem_row(&curve, &round_gem(3., 2.), None, &CurveParams::spacing(1.), 0.1, fit, false, &Limits::default()).unwrap();
        assert_eq!(plan.count(), 3);
        for pair in plan.stations.windows(2) {
            let distance = (0..3).map(|i| (pair[0].point[i] - pair[1].point[i]).powi(2)).sum::<f64>().sqrt();
            let clearance = distance - (pair[0].spec.length_mm + pair[1].spec.length_mm) * 0.5;
            assert!(clearance >= 0.1 - 1e-7, "{fit:?}: clearance {clearance}");
            if fit != RowFit::Spacing { assert!((clearance - 0.1).abs() < 1e-7); }
        }
    }
}

#[test]
fn fitted_long_circle_range_protects_clearance_across_the_unused_arc() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 3., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let total = 6.0 * std::f64::consts::PI;
    let params = CurveParams::spacing(1.).with_range(0., Some(total * 0.9));
    let gem = round_gem(3., 2.);
    assert!(fit_gem_row(&curve, &gem, None, &params, 0.1, RowFit::Spacing, false, &Limits::default()).is_err());
    for fit in [RowFit::Fixed, RowFit::SizeGems] {
        let plan = fit_gem_row(&curve, &gem, None, &params, 0.1, fit, false, &Limits::default()).unwrap();
        assert!(plan.count() > 2);
        for (index, a) in plan.stations.iter().enumerate() {
            for b in plan.stations.iter().skip(index + 1) {
                let distance = (0..3).map(|i| (a.point[i] - b.point[i]).powi(2)).sum::<f64>().sqrt();
                let clearance = distance - (a.spec.length_mm + b.spec.length_mm) * 0.5;
                assert!(clearance >= 0.1 - 1e-7, "{fit:?}: clearance {clearance}");
            }
        }
    }
}

#[test]
fn closed_circle_checks_the_actual_station_count_against_the_budget() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = Curve::Circle { center: [0., 0., 0.], x: [1., 0., 0.], y: [0., 1., 0.],
        radius: 1., domain: [0., std::f64::consts::TAU], angle_domain: None };
    let limits = Limits { max_outputs: 1, ..Limits::default() };
    let one = fit_gem_row(&curve, &round_gem(2.5, 1.5), None, &CurveParams::spacing(1.),
        0.1, RowFit::Spacing, false, &limits).unwrap();
    assert_eq!(one.count(), 1);
    assert!(fit_gem_row(&curve, &round_gem(1.0, 0.7), None, &CurveParams::spacing(1.),
        0.1, RowFit::Spacing, false, &limits).is_err());
}

#[test]
fn row_fit_negative_gap_requires_explicit_overlap_and_positive_pitch() {
    use lamynus_core::gem_placement::{RowFit, fit_gem_row};
    let curve = line([0., 0., 0.], [20., 0., 0.]);
    let gem = round_gem(2., 1.3);
    let params = CurveParams::spacing(3.);
    assert!(fit_gem_row(&curve, &gem, None, &params, -0.1, RowFit::Fixed, false, &Limits::default()).is_err());
    let overlap = params.with_overlap(true);
    let plan = fit_gem_row(&curve, &gem, None, &overlap, -0.1, RowFit::Fixed, false, &Limits::default()).unwrap();
    assert!(plan.gaps_mm.iter().all(|gap| (*gap - 1.9).abs() < 1e-7));
    assert!(fit_gem_row(&curve, &gem, None, &overlap, -2.0, RowFit::Fixed, false, &Limits::default()).is_err());
}

#[test]
fn partial_row_rejects_invalid_spec_after_last_fitting_station() {
    use lamynus_core::gem_placement::{GemCurveAnchor, place_gem_count_on_curve_with_offsets};
    let curve = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let valid = round_gem(2.0, 1.3);
    let mut invalid = valid.clone();
    invalid.width_mm = -1.0;
    let params = CurveParams::spacing(0.2);
    let result = place_gem_count_on_curve_with_offsets(&curve, &[valid, invalid], &params, 0.2,
        false, false, None, [0.0, 0.0], GemCurveAnchor::Girdle, &Limits::default());
    assert!(result.is_err());
}

#[test]
fn flipped_target_orientation_reverses_singular_fallback_frame() {
    let curve = line([1.0, 0.0, 0.0], [11.0, 0.0, 0.0]);
    let gem = round_gem(2.0, 1.3);
    for (normal, flipped) in [
        (Orientation::TowardOrigin { flipped: false }, Orientation::TowardOrigin { flipped: true }),
        (Orientation::TowardYAxis { flipped: false }, Orientation::TowardYAxis { flipped: true }),
        (Orientation::TowardPoint { point: [0.0; 3], flipped: false }, Orientation::TowardPoint { point: [0.0; 3], flipped: true }),
    ] {
        let a = place_on_curve(&curve, &gem, &CurveParams::spacing(5.0).with_orientation(normal), &Limits::default()).unwrap();
        let b = place_on_curve(&curve, &gem, &CurveParams::spacing(5.0).with_orientation(flipped), &Limits::default()).unwrap();
        for (a, b) in a.stations.iter().zip(&b.stations) {
            assert!((0..3).all(|axis| (a.axis[axis] + b.axis[axis]).abs() < 1e-9));
        }
    }
}

#[test]
fn gem_list_measures_centre_distance_on_a_curved_path() {
    let curve = Curve::Circle {
        center: [0.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        radius: 10.0,
        domain: [0.0, std::f64::consts::PI],
        angle_domain: None,
    };
    let specs = [round_gem(4.0, 2.6), round_gem(6.0, 3.9)];
    let result = place_gem_list_on_curve(
        &curve, &specs, &CurveParams::spacing(8.0), 1.0, false, &Limits::default()
    ).unwrap();
    let a = result.stations[0].point;
    let b = result.stations[1].point;
    let chord = ((0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>()).sqrt();
    assert!((chord - 6.0).abs() < 1.0e-7);
    assert!((result.stations[1].arc_length_mm - 20.0 * 0.3_f64.asin()).abs() < 1.0e-7);
}

#[test]
fn gem_list_wraps_a_closed_curve_and_can_run_backwards() {
    let radius = 10.0;
    let total = 2.0 * std::f64::consts::PI * radius;
    let curve = Curve::Circle {
        center: [0.0, 0.0, 0.0], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0],
        radius, domain: [0.0, 2.0 * std::f64::consts::PI], angle_domain: None,
    };
    let specs = vec![round_gem(4.0, 2.6); 3];
    let params = CurveParams::spacing(8.0).with_range(total * 0.95, None);
    let forward = place_gem_list_on_curve(&curve, &specs, &params, 0.2, false, &Limits::default()).unwrap();
    assert!(forward.stations[1].arc_length_mm < forward.stations[0].arc_length_mm);
    assert!(forward.gaps_mm.iter().all(|gap| *gap > 0.0));
    let reverse = place_gem_list_on_curve(&curve, &specs, &params, 0.2, true, &Limits::default()).unwrap();
    assert!(reverse.stations[1].arc_length_mm < reverse.stations[0].arc_length_mm);
    assert!(reverse.gaps_mm.iter().all(|gap| *gap > 0.0));
}

#[test]
fn tapered_spacing_uses_neighbor_widths_on_a_closed_curve() {
    let radius = 10.0;
    let total = std::f64::consts::TAU * radius;
    let curve = Curve::Circle { center: [0.0; 3], x: [1.0,0.0,0.0], y: [0.0,1.0,0.0],
        radius, domain: [0.0, std::f64::consts::TAU], angle_domain: None };
    let specs = vec![round_gem(6.0,3.9), round_gem(4.0,2.6), round_gem(2.0,1.3)];
    let params = CurveParams::spacing(8.0).with_range(total * 0.95, None);
    for reverse in [false, true] {
        let result = place_gem_list_on_curve_with_taper(&curve, &specs, &params, 1.0, reverse, true, &Limits::default()).unwrap();
        for (pair, target) in result.stations.windows(2).zip([6.25, 3.75]) {
            let chord = (0..3).map(|i| (pair[0].point[i] - pair[1].point[i]).powi(2)).sum::<f64>().sqrt();
            assert!((chord - target).abs() < 1e-7);
        }
        assert_eq!(result.stations.len(), 3);
        assert!(result.gaps_mm.iter().all(|gap| *gap > 0.0));
    }
}

/// A surface whose V tangent vanishes everywhere: it has no normal.
fn degenerate_surface() -> NurbsSurface {
    NurbsSurface {
        degree: [1, 1],
        size: [2, 2],
        poles: vec![
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        weights: vec![1.0; 4],
        knots: [vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]],
        domain: [[0.0, 1.0], [0.0, 1.0]],
        periodic: [false, false],
        reversed: false,
    }
}

#[test]
fn even_spacing_uses_arc_length_on_a_straight_curve() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let placement = place_on_curve(
        &curve,
        &round_gem(6.0, 3.9),
        &CurveParams::spacing(10.0),
        &limits,
    )
    .unwrap();
    assert_eq!(placement.count(), 11);
    for (index, station) in placement.stations.iter().enumerate() {
        assert_eq!(station.index, index);
        assert!((station.arc_length_mm - index as f64 * 10.0).abs() <= 1e-9);
        assert!(close(station.point, [index as f64 * 10.0, 0.0, 0.0], 1e-9));
        assert!(station.frame_is_orthonormal(), "station {index}");
    }
    // Upright on a horizontal line: the table faces world +Z.
    assert!(close(placement.stations[0].axis, [0.0, 0.0, 1.0], 1e-12));
    for gap in &placement.gaps_mm {
        assert!((gap - 10.0).abs() <= 1e-9);
    }
}

#[test]
fn start_and_end_bounds_limit_the_row() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let params = CurveParams::spacing(10.0).with_range(20.0, Some(60.0));
    let placement = place_on_curve(&curve, &round_gem(6.0, 3.9), &params, &limits).unwrap();
    assert_eq!(placement.count(), 5);
    assert!((placement.stations[0].arc_length_mm - 20.0).abs() <= 1e-9);
    assert!((placement.stations[4].arc_length_mm - 60.0).abs() <= 1e-9);
    assert_eq!(placement.range, [20.0, 60.0]);

    // A degenerate range still hosts the single station at its start.
    let single = CurveParams::spacing(10.0).with_range(95.0, Some(95.0));
    let single = place_on_curve(&curve, &round_gem(6.0, 3.9), &single, &limits).unwrap();
    assert_eq!(single.count(), 1);
    assert!((single.stations[0].arc_length_mm - 95.0).abs() <= 1e-9);
}

#[test]
fn closed_curve_partial_range_keeps_distinct_endpoint() {
    let limits = Limits::default();
    let circle = circle_through([10., 0., 0.], [0., 10., 0.], [-10., 0., 0.]).unwrap();
    let total = arc_length(&circle, &limits).unwrap();
    let quarter = total / 4.;
    let params = CurveParams::spacing(quarter).with_range(quarter, Some(total));
    let plan = place_on_curve(&circle, &round_gem(3., 2.), &params, &limits).unwrap();
    assert_eq!(plan.count(), 4);
    assert!((plan.stations.last().unwrap().arc_length_mm - total).abs() < 1e-6);
    assert!(!close(plan.stations[0].point, plan.stations.last().unwrap().point, 1e-6));
}

#[test]
fn closed_curve_seam_overlap_respects_gem_sizes_and_override() {
    let limits = Limits::default();
    let circle = circle_through([10., 0., 0.], [0., 10., 0.], [-10., 0., 0.]).unwrap();
    let total = arc_length(&circle, &limits).unwrap();
    let params = CurveParams::spacing(total / 4.2);
    let small = round_gem(3., 2.);
    let large = round_gem(6., 3.9);
    let specs = vec![small.clone(), small.clone(), small.clone(), small.clone(), large.clone()];
    assert!(place_on_curve(&circle, &large, &params, &limits).is_err());
    assert!(place_on_curve_variable(&circle, &specs, &params, &limits).is_err());
    let overlap = params.with_overlap(true);
    assert_eq!(place_on_curve(&circle, &large, &overlap, &limits).unwrap().count(), 5);
    assert_eq!(place_on_curve_variable(&circle, &specs, &overlap, &limits).unwrap().count(), 5);
    let partial = CurveParams::spacing((total - 1.) / 4.).with_range(1., Some(total));
    assert!(place_on_curve(&circle, &small, &partial, &limits).is_err(),
        "even a partial range can leave its ends overlapping across the seam");
    assert_eq!(place_on_curve(&circle, &small, &partial.with_overlap(true), &limits).unwrap().count(), 5);
}

#[test]
fn closed_curve_seam_is_not_duplicated() {
    let limits = Limits::default();
    let circle = circle_through([10.0, 0.0, 0.0], [0.0, 10.0, 0.0], [-10.0, 0.0, 0.0]).unwrap();
    let total = arc_length(&circle, &limits).unwrap();
    let quarter = total / 4.0;
    let placement = place_on_curve(
        &circle,
        &round_gem(3.0, 2.0),
        &CurveParams::spacing(quarter),
        &limits,
    )
    .unwrap();
    assert!(placement.closed);
    assert_eq!(placement.count(), 4, "the seam station must be dropped");
    for station in &placement.stations {
        assert!(station.arc_length_mm < total - 1e-6);
    }
    // The seam gap closes the ring, so the row stays evenly spaced across the seam.
    let seam_gap = placement.gaps_mm.last().copied().unwrap();
    assert!((seam_gap - quarter).abs() <= 1e-6);
    assert!((placement.min_gap_mm().unwrap() - quarter).abs() <= 1e-6);
}

#[test]
fn a_stone_longer_than_the_spacing_is_refused_unless_overlap_is_requested() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let spec = round_gem(6.0, 3.9);
    let refused = place_on_curve(&curve, &spec, &CurveParams::spacing(4.0), &limits);
    assert!(refused.is_err(), "6 mm stone on 4 mm pitch must be refused");
    let allowed = place_on_curve(
        &curve,
        &spec,
        &CurveParams::spacing(4.0).with_overlap(true),
        &limits,
    )
    .unwrap();
    assert_eq!(allowed.count(), 26);
}

#[test]
fn invalid_parameters_are_typed_refusals() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let spec = round_gem(6.0, 3.9);
    assert!(place_on_curve(&curve, &spec, &CurveParams::spacing(0.0), &limits).is_err());
    assert!(place_on_curve(&curve, &spec, &CurveParams::spacing(-2.0), &limits).is_err());
    assert!(
        place_on_curve(
            &curve,
            &spec,
            &CurveParams::spacing(10.0).with_range(-1.0, None),
            &limits
        )
        .is_err()
    );
    assert!(
        place_on_curve(
            &curve,
            &spec,
            &CurveParams::spacing(10.0).with_range(0.0, Some(150.0)),
            &limits
        )
        .is_err()
    );
    assert!(
        place_on_curve(
            &curve,
            &spec,
            &CurveParams::spacing(10.0).with_rotation(f64::NAN),
            &limits
        )
        .is_err()
    );
    // A curve with no length cannot host a row.
    let point_curve = line([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
    assert!(place_on_curve(&point_curve, &spec, &CurveParams::spacing(10.0), &limits).is_err());
}

#[test]
fn taper_changes_diameter_monotonically_and_keeps_every_stone_valid() {
    let start = round_gem(8.0, 5.2);
    let end = round_gem(4.0, 2.6);
    let specs = taper_specs(&start, &end, 5).unwrap();
    assert_eq!(specs.len(), 5);
    assert!((specs[0].length_mm - 8.0).abs() <= 1e-12);
    assert!((specs[4].length_mm - 4.0).abs() <= 1e-12);
    for pair in specs.windows(2) {
        assert!(pair[0].length_mm > pair[1].length_mm);
        assert!(pair[0].width_mm > pair[1].width_mm);
        assert!(pair[0].depth_mm() > pair[1].depth_mm());
    }
    assert_eq!(taper_specs(&start, &end, 0).unwrap_err(), lamynus_core::Error::Invalid("gem taper count"));

    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let placement = place_on_curve_variable(
        &curve,
        &specs,
        &CurveParams::spacing(25.0),
        &limits,
    )
    .unwrap();
    assert_eq!(placement.count(), 5);
    for (station, spec) in placement.stations.iter().zip(specs.iter()) {
        assert_eq!(&station.spec, spec);
    }
}

#[test]
fn variable_list_places_each_stone_in_order() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let specs = vec![round_gem(6.0, 3.9), round_gem(4.0, 2.6), round_gem(4.0, 2.6)];
    let params = CurveParams::spacing(40.0).with_range(10.0, None);
    let placement = place_on_curve_variable(&curve, &specs, &params, &limits).unwrap();
    assert_eq!(placement.count(), 3);
    assert!((placement.stations[0].arc_length_mm - 10.0).abs() <= 1e-9);
    assert!((placement.stations[2].arc_length_mm - 90.0).abs() <= 1e-9);
    for (station, spec) in placement.stations.iter().zip(specs.iter()) {
        assert_eq!(&station.spec, spec);
    }
    // Empty and mismatched lists are refusals, not silent truncation.
    assert!(place_on_curve_variable(&curve, &[], &params, &limits).is_err());
    let mismatched = vec![round_gem(6.0, 3.9), round_gem(6.0, 3.9)];
    assert!(place_on_curve_variable(&curve, &mismatched, &params, &limits).is_err());
}

#[test]
fn count_matches_an_independent_fit_calculation() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let spec = round_gem(6.0, 3.9);
    let fit = count_on_curve(&curve, &spec, 2.0, 0.0, &limits).unwrap();
    assert!(fit.fits);
    assert_eq!(fit.count, 12);
    assert!((fit.spacing_mm - 8.0).abs() <= 1e-12);
    let occupied = fit.count as f64 * spec.length_mm + (fit.count as f64 - 1.0) * 2.0;
    assert!(occupied <= fit.usable_mm + 1e-9);
    assert!((fit.first_center_mm - 3.0).abs() <= 1e-12);
    assert!((fit.last_center_mm - 91.0).abs() <= 1e-12);

    // The same count is reproduced by an actual placement at the reported pitch.
    let placement = place_on_curve(
        &curve,
        &spec,
        &CurveParams::spacing(fit.spacing_mm).with_range(fit.first_center_mm, Some(fit.last_center_mm)),
        &limits,
    )
    .unwrap();
    assert_eq!(placement.count(), fit.count);

    let short = count_on_curve(&curve, &spec, 2.0, 10.0, &limits).unwrap();
    assert!(short.fits);
    assert_eq!(short.count, 10);
    assert!(
        short.count as f64 * spec.length_mm + (short.count as f64 - 1.0) * 2.0
            <= short.usable_mm + 1e-9
    );

    // A curve that cannot hold one stone reports zero instead of a negative count.
    let tiny = line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let none = count_on_curve(&tiny, &spec, 1.0, 0.0, &limits).unwrap();
    assert_eq!(none.count, 0);
    assert!(!none.fits);
    assert!(count_on_curve(&curve, &spec, -1.0, 0.0, &limits).is_err());
    assert!(count_on_curve(&curve, &spec, 1.0, -1.0, &limits).is_err());
}

#[test]
fn multi_curve_run_is_atomic() {
    let limits = Limits::default();
    let curves = vec![
        line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        line([0.0, 20.0, 0.0], [0.0, 80.0, 0.0]),
    ];
    let multi = place_on_curves(&curves, &round_gem(6.0, 3.9), &CurveParams::spacing(10.0), &limits)
        .unwrap();
    assert_eq!(multi.groups.len(), 2);
    assert_eq!(multi.groups[0].count(), 11);
    assert_eq!(multi.groups[1].count(), 7);
    assert_eq!(multi.stations(), 18);
    assert!(!multi.is_empty());

    // One bad path fails the whole call: the caller never sees a partial row.
    let broken = vec![
        line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        line([5.0, 5.0, 5.0], [5.0, 5.0, 5.0]),
    ];
    assert!(
        place_on_curves(&broken, &round_gem(6.0, 3.9), &CurveParams::spacing(10.0), &limits).is_err()
    );
    assert!(place_on_curves(&[], &round_gem(6.0, 3.9), &CurveParams::spacing(10.0), &limits).is_err());
}

#[test]
fn surface_frame_is_orthonormal_and_uses_the_surface_normal() {
    let limits = Limits::default();
    let surface = plane_z(0.0);
    let params = SurfaceParams::new(vec![[0.5, 0.5], [0.25, 0.75]]);
    let placement = place_on_surface(&surface, &[round_gem(6.0, 3.9)], &params, &limits).unwrap();
    assert_eq!(placement.count(), 2);
    let first = &placement.stations[0];
    assert!(close(first.point, [50.0, 50.0, 0.0], 1e-9));
    assert!(close(first.axis, [0.0, 0.0, 1.0], 1e-12));
    assert_eq!(first.uv, Some([0.5, 0.5]));
    assert!(first.frame_is_orthonormal());
    assert!(close(placement.stations[1].point, [25.0, 75.0, 0.0], 1e-9));

    let lifted = SurfaceParams {
        uv: vec![[0.5, 0.5]],
        z_offset_mm: 2.0,
        rotation_deg: 0.0,
    };
    let lifted = place_on_surface(&surface, &[round_gem(6.0, 3.9)], &lifted, &limits).unwrap();
    assert!(close(lifted.stations[0].point, [50.0, 50.0, 2.0], 1e-9));
    // The stone itself is untouched by the offset.
    assert!((lifted.stations[0].spec.length_mm - 6.0).abs() <= 1e-12);
}

#[test]
fn surface_parameter_outside_the_domain_is_refused() {
    let limits = Limits::default();
    let surface = plane_z(0.0);
    let spec = round_gem(6.0, 3.9);
    for uv in [[1.5, 0.5], [0.5, -0.2], [f64::NAN, 0.5]] {
        let params = SurfaceParams::new(vec![uv]);
        assert!(
            place_on_surface(&surface, std::slice::from_ref(&spec), &params, &limits).is_err(),
            "uv {uv:?} must be refused"
        );
    }
    assert!(
        place_on_surface(&surface, &[], &SurfaceParams::new(vec![[0.5, 0.5]]), &limits).is_err()
    );
}

#[test]
fn degenerate_surface_has_no_normal_and_is_refused() {
    let limits = Limits::default();
    let surface = degenerate_surface();
    surface.validate(&limits).unwrap();
    let params = SurfaceParams::new(vec![[0.5, 0.5]]);
    assert!(place_on_surface(&surface, &[round_gem(6.0, 3.9)], &params, &limits).is_err());
    assert!(
        splop_station(
            &surface,
            [5.0, 5.0, 5.0],
            &round_gem(6.0, 3.9),
            &SplopParams::default(),
            &limits
        )
        .is_err()
    );
}

#[test]
fn profile_and_guides_are_built_without_touching_the_placement() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
    let placement =
        place_on_curve(&curve, &round_gem(4.0, 2.6), &CurveParams::spacing(10.0), &limits).unwrap();
    let before = placement.clone();
    let guides = profile_and_guides(&placement, &limits).unwrap();
    assert_eq!(guides.table_points.len(), 3);
    assert_eq!(guides.guides.len(), 3);
    assert!(arc_length(&guides.profile, &limits).unwrap() > 0.0);
    assert!(arc_length(&guides.girdle, &limits).unwrap() > 0.0);
    for guide in &guides.guides {
        assert!(arc_length(guide, &limits).unwrap() > 0.0);
    }
    // The profile sits on the table plane, one stone depth above the girdle line.
    assert!(close(guides.table_points[0], [0.0, 0.0, 2.6], 1e-9));
    // The placement is pure data and was not modified.
    assert_eq!(placement, before);

    // One station cannot describe a profile.
    let single = place_on_curve(
        &curve,
        &round_gem(4.0, 2.6),
        &CurveParams::spacing(100.0).with_range(0.0, Some(0.0)),
        &limits,
    )
    .unwrap();
    assert_eq!(single.count(), 1);
    assert!(profile_and_guides(&single, &limits).is_err());
}

#[test]
fn follow_recomputes_stations_and_reports_shortened_conflicts() {
    let limits = Limits::default();
    let source = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let mut placement =
        place_on_curve(&source, &round_gem(6.0, 3.9), &CurveParams::spacing(20.0), &limits)
            .unwrap();
    assert_eq!(placement.count(), 6);
    let ids: Vec<_> = placement
        .stations
        .iter_mut()
        .map(|station| {
            let gem = lamynus_core::gem::GemId::new();
            station.gem = Some(gem);
            gem
        })
        .collect();

    // The source is rotated and shortened: three stations remain, three are conflicts.
    let edited = line([0.0, 0.0, 0.0], [0.0, 50.0, 0.0]);
    let outcome = follow_placement(&placement, &edited, &limits).unwrap();
    assert_eq!(outcome.placement.count(), 3);
    assert_eq!(outcome.conflicts.len(), 3);
    assert_eq!(outcome.conflicts[0].station, 3);
    assert_eq!(outcome.conflicts[0].gem, Some(ids[3]));
    assert_eq!(outcome.conflicts[0].reason, "source curve shortened");
    for (index, station) in outcome.placement.stations.iter().enumerate() {
        assert_eq!(station.gem, Some(ids[index]), "identity must survive");
        assert!(close(station.point, [0.0, index as f64 * 20.0, 0.0], 1e-9));
        assert!(outcome.movement_mm[index] >= 0.0);
    }
    assert!(outcome.movement_mm[1] > 1.0, "the row really moved");
}

#[test]
fn follow_on_a_longer_curve_keeps_existing_ids_and_adds_stations() {
    let limits = Limits::default();
    let source = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let mut placement =
        place_on_curve(&source, &round_gem(6.0, 3.9), &CurveParams::spacing(20.0), &limits)
            .unwrap();
    let ids: Vec<_> = placement
        .stations
        .iter_mut()
        .map(|station| {
            let gem = lamynus_core::gem::GemId::new();
            station.gem = Some(gem);
            gem
        })
        .collect();
    let longer = line([0.0, 0.0, 0.0], [140.0, 0.0, 0.0]);
    let outcome = follow_placement(&placement, &longer, &limits).unwrap();
    assert!(outcome.conflicts.is_empty());
    assert_eq!(outcome.placement.count(), 8);
    for (index, gem) in ids.iter().enumerate() {
        assert_eq!(outcome.placement.stations[index].gem, Some(*gem));
    }
    for station in outcome.placement.stations.iter().skip(ids.len()) {
        assert_eq!(station.gem, None, "an appended station has no identity yet");
        assert_eq!(&station.spec, &outcome.placement.stations[0].spec);
    }
}

#[test]
fn flow_carries_gem_frames_along_the_target_curve() {
    let limits = Limits::default();
    let source = line([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
    let target = line([0.0, 0.0, 0.0], [0.0, 100.0, 0.0]);
    let placement =
        place_on_curve(&source, &round_gem(6.0, 3.9), &CurveParams::spacing(25.0), &limits)
            .unwrap();
    let flowed = flow_placement(&source, &target, &placement, &limits).unwrap();
    assert_eq!(flowed.count(), placement.count());
    for (index, station) in flowed.stations.iter().enumerate() {
        assert!(close(station.point, [0.0, index as f64 * 25.0, 0.0], 1e-6));
        // The frame turned with the tangent; the stone kept its size.
        assert!((station.spec.length_mm - 6.0).abs() <= 1e-12);
        assert!(station.frame_is_orthonormal());
    }
    assert!(close(flowed.stations[0].axis, [0.0, 0.0, 1.0], 1e-9));
}

#[test]
fn curve_flow_preserves_tilt_and_offset_of_the_existing_frame() {
    use lamynus_core::gem_placement::{flow_station, station_at_arc};
    let limits = Limits::default();
    let source = line([0., 0., 0.], [10., 0., 0.]);
    let target = line([0., 0., 0.], [0., 10., 0.]);
    let mut station = station_at_arc(&source, 5., &round_gem(2., 1.3), &CurveParams::spacing(3.), &limits).unwrap();
    let c = std::f64::consts::FRAC_1_SQRT_2;
    station.transform = lamynus_core::geometry::Transform([[1., 0., 0., 5.], [0., c, -c, 2.], [0., c, c, 3.], [0., 0., 0., 1.]]);
    station.point = [5., 2., 3.];
    station.axis = [0., -c, c];
    let flowed = flow_station(&source, &target, &station, &limits).unwrap();
    assert!(close(flowed.point, [-2., 5., 3.], 1e-6));
    assert!(close(flowed.axis, [c, 0., c], 1e-6));
    assert!(close(flowed.transform.point([1., 0., 0.]).unwrap(), [-2., 6., 3.], 1e-6));
    assert!(flowed.frame_is_orthonormal());
}

#[test]
fn flow_between_surfaces_keeps_stone_proportions() {
    let limits = Limits::default();
    let base = plane_z(0.0);
    let target = plane_z(50.0);
    let curve = line([10.0, 50.0, 0.0], [90.0, 50.0, 0.0]);
    let placement =
        place_on_curve(&curve, &round_gem(6.0, 3.9), &CurveParams::spacing(20.0), &limits)
            .unwrap();
    let flowed = flow_surface_placement(&base, &target, &placement, &limits).unwrap();
    assert_eq!(flowed.count(), 5);
    for (index, station) in flowed.stations.iter().enumerate() {
        let x = 10.0 + index as f64 * 20.0;
        assert!(close(station.point, [x, 50.0, 50.0], 1e-6));
        assert!(close(station.axis, [0.0, 0.0, 1.0], 1e-9));
        assert!((station.spec.length_mm - 6.0).abs() <= 1e-12);
        assert!((station.spec.depth_mm() - placement.stations[index].spec.depth_mm()).abs() <= 1e-12);
    }
}

#[test]
fn surface_flow_carries_uv_orientation_and_offset_even_with_equal_normals() {
    use lamynus_core::{deform, geometry::Transform, surface_kernel};
    let limits = Limits::default();
    let base = surface_kernel::plane([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits).unwrap();
    let target = surface_kernel::plane([20., 0., 5.], [0., 1., 0.], [-1., 0., 0.], 10., 10., &limits).unwrap();
    let placement = Transform::translation([2., 3., 1.]);
    let result = deform::rigid_flow(&base, &target, &placement, &limits).unwrap();
    assert!(close(result.point([0., 0., 0.]).unwrap(), [17., 2., 6.], 1e-6));
    assert!(close(result.point([1., 0., 0.]).unwrap(), [17., 3., 6.], 1e-6));
    let mapped = deform::flow_along_surface(&base, &target, &Geometry::Point([0., 0., 0.]), &placement, &limits).unwrap();
    let Geometry::Point(local) = mapped else { panic!("expected point") };
    assert!(close(placement.point(local).unwrap(), [17., 2., 6.], 1e-6));
}

#[test]
fn rigid_surface_flow_follows_cylinder_uv_and_preserves_offset() {
    use lamynus_core::{deform, geometry::Transform, surface_kernel};
    let limits = Limits::default();
    let base = surface_kernel::plane([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits).unwrap();
    let target = surface_kernel::cylinder([0., 0., 0.], [1., 0., 0.], [0., 1., 0.], 10., 10., &limits).unwrap();
    let uv = [0.5, 0.5];
    let point = surface_kernel::evaluate(&target, uv[0], uv[1], &limits).unwrap();
    let normal = surface_kernel::normal(&target, uv[0], uv[1], &limits).unwrap();
    let tangent = surface_kernel::derivatives(&target, uv[0], uv[1], &limits).unwrap().du;
    let length = tangent.iter().map(|v| v*v).sum::<f64>().sqrt();
    let result = deform::rigid_flow(&base, &target, &Transform::translation([5., 5., 1.]), &limits).unwrap();
    let origin = result.point([0.;3]).unwrap();
    for i in 0..3 {
        assert!((origin[i] - point[i] - normal[i]).abs() < 1e-6);
        assert!((result.0[i][0] - tangent[i] / length).abs() < 1e-6);
        assert!((result.0[i][2] - normal[i]).abs() < 1e-6);
    }
}

#[test]
fn splop_is_rigid_and_orients_to_the_surface_normal() {
    let limits = Limits::default();
    let surface = plane_z(0.0);
    let spec = round_gem(6.0, 3.9);
    let params = SplopParams {
        z_offset_mm: 1.0,
        rotation_deg: 0.0,
        x_hint: [1.0, 0.0, 0.0],
    };
    let station = splop_station(&surface, [50.0, 50.0, 20.0], &spec, &params, &limits).unwrap();
    assert!(close(station.point, [50.0, 50.0, 1.0], 1e-6));
    assert!(close(station.axis, [0.0, 0.0, 1.0], 1e-9));
    assert!(station.frame_is_orthonormal());
    assert_eq!(&station.spec, &spec, "splop must not deform the stone");
    let uv = station.uv.unwrap();
    assert!((uv[0] - 0.5).abs() <= 1e-6 && (uv[1] - 0.5).abs() <= 1e-6);
    // A non-finite reference point is a typed refusal.
    assert!(
        splop_station(&surface, [f64::NAN, 0.0, 0.0], &spec, &params, &limits).is_err()
    );
}

#[test]
fn placement_link_round_trips_through_the_extension_and_save() {
    let gem = lamynus_core::gem::GemId::new();
    let source = ObjectId::new();
    let link = PlacementLink::new(
        gem,
        PlacementSource::Curve { id: source },
        12.5,
        0.25,
        7,
        10.0,
        0.5,
    )
    .unwrap();
    assert!(link.is_live());
    assert_eq!(link.state, LinkState::Active);
    assert_eq!(link.source.tag(), "curve");

    let extension = link.to_extension().unwrap();
    assert!(!link.to_json().unwrap().contains("y_offset_mm"), "legacy zero-offset payload stays compatible");
    assert!(!link.to_json().unwrap().contains("x_offset_mm"));
    assert_eq!(PlacementLink::from_json(&link.to_json().unwrap()).unwrap().x_offset_mm, 0.0);
    let along = link.clone().with_x_offset(-0.25).unwrap();
    assert_eq!(PlacementLink::from_json(&along.to_json().unwrap()).unwrap().x_offset_mm, -0.25);
    assert!(link.clone().with_x_offset(f64::NAN).is_err());
    assert!(!link.to_json().unwrap().contains("curve_orientation"));
    assert_eq!(PlacementLink::from_json(&link.to_json().unwrap()).unwrap().y_offset_mm, 0.0);
    let shifted = link.clone().with_y_offset(-1.25).unwrap();
    assert_eq!(PlacementLink::from_json(&shifted.to_json().unwrap()).unwrap().y_offset_mm, -1.25);
    let framed = shifted.with_curve_frame(lamynus_core::gem_placement::Orientation::TowardOrigin { flipped: true }, 25.0).unwrap();
    assert_eq!(PlacementLink::from_json(&framed.to_json().unwrap()).unwrap(), framed);
    let reopened = PlacementLink::from_extension(&extension).unwrap();
    assert_eq!(reopened, link);
    assert_eq!(PlacementLink::from_json(&link.to_json().unwrap()).unwrap(), link);
    assert!(extension_slot_known(GEM_PLACEMENT_EXTENSION_SLOT));

    // Save/reopen: the link survives a full document JSON round trip on the entity.
    let mut document = Document::new("gems");
    let mut entity = Entity::new("gem", Geometry::Point([0.0, 0.0, 0.0]), None);
    entity
        .extensions
        .insert(GEM_PLACEMENT_EXTENSION_SLOT.to_owned(), extension);
    let id = entity.id;
    document.entities.insert(id, entity);
    let saved = serde_json::to_string(&document).unwrap();
    let reopened_document: Document = serde_json::from_str(&saved).unwrap();
    let slot = reopened_document.entities[&id]
        .extensions
        .get(GEM_PLACEMENT_EXTENSION_SLOT)
        .expect("slot survives save");
    assert_eq!(PlacementLink::from_extension(slot).unwrap(), link);
}

#[test]
fn placement_link_rejects_a_broken_record_and_tracks_state() {
    let nil_gem = lamynus_core::gem::GemId(ObjectId::nil());
    assert!(
        PlacementLink::new(
            nil_gem,
            PlacementSource::Curve {
                id: ObjectId::new()
            },
            0.0,
            0.0,
            1,
            1.0,
            0.0,
        )
        .is_err()
    );
    let link = PlacementLink::new(
        lamynus_core::gem::GemId::new(),
        PlacementSource::Surface {
            id: ObjectId::new(),
        },
        0.0,
        0.5,
        3,
        5.0,
        0.0,
    )
    .unwrap()
    .with_uv([0.25, 0.5])
    .unwrap();
    let mut broken = link.clone();
    broken.mark_broken().unwrap();
    assert_eq!(broken.state, LinkState::Broken);
    assert!(!broken.is_live());
    let mut conflict = link.clone();
    conflict.mark_conflict().unwrap();
    assert_eq!(conflict.state, LinkState::Conflict);
    let mut refreshed = conflict.clone();
    refreshed.refresh(4, 8.0, 0.4).unwrap();
    assert_eq!(refreshed.state, LinkState::Active);
    assert_eq!(refreshed.source_revision, 4);
    // A stale revision is refused instead of overwriting a newer station.
    assert!(refreshed.clone().refresh(2, 1.0, 0.1).is_err());

    // A payload with an unknown member or a foreign schema is refused.
    let mut value: serde_json::Value = serde_json::from_str(&link.to_json().unwrap()).unwrap();
    value["schema"] = serde_json::Value::String("lamynus.gem_placement.v0".to_owned());
    assert!(PlacementLink::from_json(&value.to_string()).is_err());
    let extension = Extension::new(1, link.to_json().unwrap()).unwrap();
    let mut payload: serde_json::Value =
        serde_json::from_str(&extension.payload).unwrap();
    payload["unknown_member"] = serde_json::Value::Bool(true);
    assert!(
        PlacementLink::from_json(&payload.to_string()).is_err(),
        "unknown members must not be silently accepted"
    );
}

#[test]
fn surface_face_link_roundtrips_and_frame_keeps_offset_when_flipped() {
    let source = ObjectId::new();
    let face = uuid::Uuid::new_v4();
    let old = PlacementLink::new(lamynus_core::gem::GemId::new(), PlacementSource::Surface { id: source },
        0., 0., 1, 1., 0.).unwrap().with_uv([0.2, 0.3]).unwrap();
    assert!(PlacementLink::from_json(&old.to_json().unwrap()).unwrap().surface_face.is_none());
    assert!(old.surface_rotation_deg.is_none() && !old.surface_flipped);
    let link = old.with_surface_face(face).unwrap().with_surface_frame(37., true).unwrap();
    assert_eq!(PlacementLink::from_extension(&link.to_extension().unwrap()).unwrap(), link);
    assert!(link.clone().with_surface_face(uuid::Uuid::nil()).is_err());
    assert!(link.clone().with_surface_frame(f64::NAN, false).is_err());
    let curve = PlacementLink::new(lamynus_core::gem::GemId::new(), PlacementSource::Curve { id: source },
        0., 0., 1, 1., 0.).unwrap();
    assert!(curve.clone().with_surface_face(face).is_err());
    assert!(curve.with_surface_frame(0., false).is_err());
    let spec = GemSpec::round(2., 1.3).unwrap();
    for flipped in [false, true] {
        let station = lamynus_core::gem_placement::station_on_surface_frame(
            [1., 2., 3.], [1., 0., 0.], [0., 0., 2.], [0.2, 0.3], &spec, 0.5, 30., flipped,
        ).unwrap();
        assert!(close(station.point, [1., 2., 3.5], 1e-12));
        assert!(close(station.axis, [0., 0., if flipped { -1. } else { 1. }], 1e-12));
        assert!(close(station.transform.point([0., 0., 0.]).unwrap(), station.point, 1e-12));
    }
}

#[test]
fn gem_follow_aligns_each_local_axis_without_moving_or_tilting_stone() {
    use lamynus_core::gem_placement::{align_gem_north, GemNorthAxis};
    use lamynus_core::geometry::Transform;
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let original = Transform([[1.,0.,0.,2.], [0.,c,-c,3.], [0.,c,c,4.], [0.,0.,0.,1.]]);
    let line = [1., c, c];
    let desired = [c, 0.5, 0.5];
    for (mode, column, sign) in [(GemNorthAxis::XPositive,0,1.), (GemNorthAxis::XNegative,0,-1.),
        (GemNorthAxis::YPositive,1,1.), (GemNorthAxis::YNegative,1,-1.)] {
        let frame = align_gem_north(original, line, mode).unwrap();
        assert!(close(frame.point([0.;3]).unwrap(), [2.,3.,4.], 1e-10));
        assert!(close([frame.0[0][2],frame.0[1][2],frame.0[2][2]], [0.,-c,c], 1e-10));
        assert!(close([frame.0[0][column],frame.0[1][column],frame.0[2][column]], desired.map(|v| v*sign), 1e-10));
    }
    assert!(align_gem_north(original, [0.,-c,c], GemNorthAxis::XPositive).is_err());
    assert!(align_gem_north(Transform::scale([2.,1.,1.]).unwrap(), line, GemNorthAxis::XPositive).is_err());
}

#[test]
fn gem_control_recipe_recomputes_from_guides_without_accumulating_rotation() {
    use lamynus_core::{gem_placement::{GemControlBinding, GemControlDirection, GemControlRecipe, GemNorthAxis}, geometry::Transform};
    let gem = Entity::new("gem", Geometry::Point([0.; 3]), None);
    let target = gem.id;
    let guide = Entity::new("guide", Geometry::Point([4., 2., 1.]), None);
    let guide_id = guide.id;
    let mut document = Document::new("control recipe");
    document.entities.insert(target, gem);
    document.entities.insert(guide_id, guide);
    let recipe = GemControlRecipe { culet: Some(GemControlBinding { object: guide_id,
        mode: GemControlDirection::Toward, away: false }), north: None,
        axis: GemNorthAxis::YPositive, reference: Transform::identity() };
    let encoded = serde_json::to_string(&recipe).unwrap();
    let recipe: GemControlRecipe = serde_json::from_str(&encoded).unwrap();
    let limits = Limits::default();
    let first = recipe.frame(&document, target, &limits).unwrap();
    document.entities.get_mut(&target).unwrap().placement = first;
    document.entities.get_mut(&guide_id).unwrap().placement = Transform::translation([0., 2., 3.]);
    let moved = recipe.frame(&document, target, &limits).unwrap();
    assert_ne!(first, moved);
    document.entities.get_mut(&target).unwrap().placement = moved;
    document.entities.get_mut(&guide_id).unwrap().placement = Transform::identity();
    let restored = recipe.frame(&document, target, &limits).unwrap();
    for i in 0..4 { for j in 0..4 { assert!((first.0[i][j] - restored.0[i][j]).abs() < 1e-10); } }
    document.entities.remove(&guide_id);
    assert!(recipe.frame(&document, target, &limits).is_err());
}

#[test]
fn gem_control_resolves_placed_point_and_curve_guides() {
    use lamynus_core::{gem_placement::{gem_control_direction, GemControlDirection}, geometry::Transform};
    let limits = Limits::default();
    let point = Geometry::Point([0., 0., 0.]);
    let direction = gem_control_direction(&point, Transform::translation([3., 4., 0.]), [0.; 3], GemControlDirection::Toward, &limits).unwrap();
    assert!(close(direction, [0.6, 0.8, 0.], 1e-10));
    let curve = Geometry::Curve(line([0., 0., 0.], [10., 0., 0.]));
    let placement = Transform::translation([0., 5., 0.]);
    let toward = gem_control_direction(&curve, placement, [2., 0., 0.], GemControlDirection::Toward, &limits).unwrap();
    let tangent = gem_control_direction(&curve, placement, [2., 0., 0.], GemControlDirection::Tangent, &limits).unwrap();
    assert!(close(toward, [0., 1., 0.], 1e-10));
    assert!(close(tangent, [1., 0., 0.], 1e-10));
    assert!(gem_control_direction(&point, Transform::identity(), [0.; 3], GemControlDirection::Toward, &limits).is_err());
    assert!(gem_control_direction(&point, Transform::identity(), [1., 0., 0.], GemControlDirection::Tangent, &limits).is_err());
}

#[test]
fn gem_control_orients_culet_and_north_without_moving_the_girdle() {
    use lamynus_core::{gem_placement::{control_gem_frame, GemNorthAxis}, geometry::Transform};
    let original = Transform::translation([2., 3., 4.]);
    let frame = control_gem_frame(original, Some([1., 0., 0.]), Some([0., 1., 0.]), GemNorthAxis::YPositive).unwrap();
    assert!(close(frame.point([0.; 3]).unwrap(), [2., 3., 4.], 1e-10));
    assert!(close([frame.0[0][2], frame.0[1][2], frame.0[2][2]], [-1., 0., 0.], 1e-10));
    assert!(close([frame.0[0][1], frame.0[1][1], frame.0[2][1]], [0., 1., 0.], 1e-10));
    let away = control_gem_frame(original, Some([-1., 0., 0.]), Some([0., -1., 0.]), GemNorthAxis::YPositive).unwrap();
    assert!(close([away.0[0][2], away.0[1][2], away.0[2][2]], [1., 0., 0.], 1e-10));
    assert!(close([away.0[0][1], away.0[1][1], away.0[2][1]], [0., -1., 0.], 1e-10));
    assert_eq!(control_gem_frame(original, None, None, GemNorthAxis::XPositive).unwrap(), original);
    assert!(control_gem_frame(original, Some([0.; 3]), None, GemNorthAxis::XPositive).is_err());
    assert!(control_gem_frame(original, Some([1., 0., 0.]), Some([1., 0., 0.]), GemNorthAxis::XPositive).is_err());
    assert!(control_gem_frame(Transform::scale([2., 1., 1.]).unwrap(), None, None, GemNorthAxis::XPositive).is_err());
}

#[test]
fn gem_follow_orders_open_and_closed_rows_without_reordering_output() {
    use lamynus_core::gem_placement::{follow_gem_north, GemNorthAxis};
    use lamynus_core::geometry::Transform;
    let open = [[6.,0.,0.], [0.,0.,0.], [3.,0.,0.]].map(Transform::translation);
    let aligned = follow_gem_north(&open, GemNorthAxis::YPositive, &Limits::default()).unwrap();
    for (before, after) in open.iter().zip(&aligned) {
        assert_eq!(before.point([0.;3]).unwrap(), after.point([0.;3]).unwrap());
        assert!(close([after.0[0][1],after.0[1][1],after.0[2][1]], [1.,0.,0.], 1e-10));
    }
    let ring = [[1.,0.,0.], [0.,1.,0.], [-1.,0.,0.], [0.,-1.,0.]].map(Transform::translation);
    let aligned = follow_gem_north(&ring, GemNorthAxis::XPositive, &Limits::default()).unwrap();
    for (before, after) in ring.iter().zip(&aligned) {
        let p = before.point([0.;3]).unwrap();
        let north = [after.0[0][0],after.0[1][0],after.0[2][0]];
        assert!((p[0]*north[0] + p[1]*north[1]).abs() < 1e-10);
    }
    let overlapping = [Transform::identity(), Transform::identity()];
    assert!(follow_gem_north(&overlapping, GemNorthAxis::XPositive, &Limits::default()).is_err());
}

#[test]
fn station_frames_are_right_handed_under_every_orientation() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    let spec = round_gem(4.0, 2.6);
    let orientations = [
        lamynus_core::gem_placement::Orientation::Upright,
        lamynus_core::gem_placement::Orientation::Axis([0.0, 1.0, 0.0]),
        lamynus_core::gem_placement::Orientation::Axis([0.0, 0.0, 1.0]),
    ];
    for orientation in orientations {
        let params = CurveParams::spacing(10.0).with_orientation(orientation);
        let placement = place_on_curve(&curve, &spec, &params, &limits).unwrap();
        for station in &placement.stations {
            assert!(station.frame_is_orthonormal(), "{orientation:?}");
        }
    }
    // SurfaceNormal is meaningless on a curve and is refused by name.
    let params = CurveParams::spacing(10.0)
        .with_orientation(lamynus_core::gem_placement::Orientation::SurfaceNormal);
    assert!(place_on_curve(&curve, &spec, &params, &limits).is_err());
}

#[test]
fn placement_is_pure_data_and_can_be_reused() {
    let limits = Limits::default();
    let curve = line([0.0, 0.0, 0.0], [40.0, 0.0, 0.0]);
    let params = CurveParams::spacing(10.0).with_z_offset(1.5);
    let first =
        place_on_curve(&curve, &round_gem(6.0, 3.9), &params, &limits).unwrap();
    let second =
        place_on_curve(&curve, &round_gem(6.0, 3.9), &params, &limits).unwrap();
    assert_eq!(first, second, "the same input must produce the same plan");
    for station in &first.stations {
        assert!(close(station.point, [station.arc_length_mm, 0.0, 1.5], 1e-9));
    }
    // A station is a value: cloning it does not share state.
    let copy: GemStation = first.stations[0].clone();
    assert_eq!(copy, first.stations[0]);
}
