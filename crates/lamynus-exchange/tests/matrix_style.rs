// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::budget::Limits;
use lamynus_exchange::matrix_style::{MatrixStyle, StyleEntry};

#[test]
fn single_prong_section_decodes_traced_radii_and_cap() {
    let real = |name: &str, value: f64| StyleEntry { name: name.into(), value_type: 3, value: value.to_le_bytes().to_vec() };
    let mut style = MatrixStyle { entries: vec![
        StyleEntry { name: "StyleSheet_Prongs".into(), value_type: 9, value: vec![1,0,0,0,0,0] },
        StyleEntry { name: "ProngMiddleOption".into(), value_type: 2, value: 4_i32.to_le_bytes().to_vec() },
        real("ProngbaseRadiusLarge", 0.4), real("ProngDrop", 1.0), real("ProngHeightLarge", 0.4),
        real("ProngFillet", 68.0), real("ProngTaper", 10.0),
    ] };
    let section = style.single_gem_prong_section().unwrap().unwrap();
    assert!((section.top_radius_mm - 0.4).abs() < 1e-12);
    assert!((section.bottom_radius_mm - 0.44).abs() < 1e-12);
    assert!((section.cap_height_mm - 0.272).abs() < 1e-12);
    assert!((section.total_height_mm - 1.4).abs() < 1e-12);
    let surface = section.local_surface(&Limits::default()).unwrap();
    assert_eq!(surface.size, [9, 9]);
    for (v, expected) in [(0.25, [0.44, 0., 0.]), (0.5, [0.4, 0., 1.128]),
        (0.75, [0.128, 0., 1.4]), (1.0, [0., 0., 1.4])] {
        let point = lamynus_core::surface_kernel::evaluate(&surface, 0.5, v, &Limits::default()).unwrap();
        assert!((0..3).all(|i| (point[i] - expected[i]).abs() < 1e-10), "{point:?}");
    }
    let mesh = section.sampled_mesh(&Limits::default()).unwrap();
    let solid = lamynus_core::settings::inspect_oriented_solid(&mesh).unwrap();
    assert!(solid.closed && solid.volume_mm3 > 0.0);
    let min_z = mesh.vertices.iter().map(|point| point[2]).fold(f64::INFINITY, f64::min);
    let max_z = mesh.vertices.iter().map(|point| point[2]).fold(f64::NEG_INFINITY, f64::max);
    assert!((min_z + 1.0).abs() < 1e-10 && (max_z - 0.4).abs() < 1e-10);
    style.entries.iter_mut().find(|entry| entry.name == "ProngTaper").unwrap().value = (-100_f64).to_le_bytes().to_vec();
    assert!(style.single_gem_prong_section().is_err());
}

fn string_value(text: &str) -> Vec<u8> {
    let chars: Vec<_> = text.encode_utf16().chain([0]).collect();
    let mut bytes = (chars.len() as u32).to_le_bytes().to_vec();
    for ch in chars { bytes.extend_from_slice(&ch.to_le_bytes()); }
    bytes
}

fn quarter_circle_value() -> Vec<u8> {
    let mut bytes = vec![0x10];
    for value in [3_u32, 1, 3, 3, 0, 0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&[0; 48]);
    bytes.extend_from_slice(&4_u32.to_le_bytes());
    for knot in [0.0_f64, 0.0, 1.0, 1.0] { bytes.extend_from_slice(&knot.to_le_bytes()); }
    bytes.extend_from_slice(&3_u32.to_le_bytes());
    let w = std::f64::consts::FRAC_1_SQRT_2;
    for point in [[1.0, 0.0, 0.0, 1.0], [w, w, 0.0, w], [0.0, 1.0, 0.0, 1.0]] {
        for value in point { bytes.extend_from_slice(&value.to_le_bytes()); }
    }
    bytes
}

#[test]
fn style_curve_preserves_rational_shape_and_knot_domain() {
    let style = MatrixStyle { entries: vec![StyleEntry {
        name: "Edge".into(), value_type: 15, value: quarter_circle_value(),
    }] };
    let bytes = style.write(&Limits::default()).unwrap();
    let decoded = MatrixStyle::read(&bytes, &Limits::default()).unwrap();
    let curve = decoded.nurbs_curve("Edge", &Limits::default()).unwrap().unwrap();
    assert_eq!(curve.knots, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    assert_eq!(curve.domain, [0.0, 1.0]);
    let point = lamynus_core::curve_ops::point_at(
        &lamynus_core::geometry::Curve::Nurbs(curve), 0.5, &Limits::default()
    ).unwrap();
    assert!((point[0] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1.0e-9);
    assert!((point[1] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1.0e-9);
    assert!(decoded.nurbs_curve("Missing", &Limits::default()).unwrap().is_none());
}

#[test]
fn edited_style_curve_roundtrips_with_rational_weights() {
    let mut style = MatrixStyle { entries: vec![
        StyleEntry { name: "Edge".into(), value_type: 15, value: quarter_circle_value() },
        StyleEntry { name: "Count".into(), value_type: 2, value: 4_i32.to_le_bytes().to_vec() },
    ] };
    let mut curve = style.nurbs_curve("Edge", &Limits::default()).unwrap().unwrap();
    for point in &mut curve.poles {
        point[0] = 3.0 * point[0] + 2.0;
        point[1] *= 2.0;
    }
    style.set_nurbs_curve("Edge", &curve, &Limits::default()).unwrap();
    let bytes = style.write(&Limits::default()).unwrap();
    let reopened = MatrixStyle::read(&bytes, &Limits::default()).unwrap();
    let actual = reopened.nurbs_curve("Edge", &Limits::default()).unwrap().unwrap();
    for (expected, actual) in curve.poles.iter().zip(&actual.poles) {
        for axis in 0..3 { assert!((expected[axis] - actual[axis]).abs() < 1.0e-12); }
    }
    assert_eq!(curve.weights, actual.weights);
    assert_eq!(reopened.entries[1].value, 4_i32.to_le_bytes());
    let before = reopened.clone();
    let mut edited = reopened;
    curve.domain[0] = 0.2;
    assert!(edited.set_nurbs_curve("Edge", &curve, &Limits::default()).is_err());
    assert_eq!(edited, before);
}

fn bezel_style() -> MatrixStyle {
    let mut entries = vec![
        StyleEntry { name: "StyleSheet_Bezel".into(), value_type: 9, value: string_value("Custom") },
        StyleEntry { name: "BezelType".into(), value_type: 2, value: 0_i32.to_le_bytes().to_vec() },
        StyleEntry { name: "BezelDoBoolean".into(), value_type: 2, value: 1_i32.to_le_bytes().to_vec() },
        StyleEntry { name: "BezelEdgeCPT".into(), value_type: 15, value: quarter_circle_value() },
        StyleEntry { name: "OtherBuilderData".into(), value_type: 9, value: string_value("keep") },
    ];
    for (name, value) in [
        ("BezelGemSize", 6.0_f64), ("BezelHeight", 1.1), ("BezelAngle", -5.0),
        ("BezelTopThickness", 0.6), ("BezelBaseThickness", 0.75), ("BezelChamfferX", 0.1),
        ("BezelChamfferZ", 0.1), ("BezelDomeHeight", 0.0), ("BezelSeatDepth", 0.15),
        ("BezelSeatLength", 0.12), ("BezelSeatAngle", 15.0), ("BezelPlacement", 0.0),
        ("BezelScale", 100.0),
    ] {
        entries.push(StyleEntry { name: name.into(), value_type: 3, value: value.to_le_bytes().to_vec() });
    }
    MatrixStyle { entries }
}

#[test]
fn boolean_bezel_base_is_explicitly_unfinished() {
    let limits = Limits::default();
    let params = bezel_style().bezel_parameters(&limits).unwrap();
    let spec = lamynus_core::gem::GemSpec::round(6., 3.9).unwrap();
    assert!(params.build_round_bezel_mesh(&spec, &limits).is_err());
    let before_cut = params.build_round_bezel_before_finger_cut(&spec, &limits).unwrap();
    let mut without_boolean = params.clone();
    without_boolean.boolean = false;
    assert_eq!(before_cut, without_boolean.build_round_bezel_mesh(&spec, &limits).unwrap());
    assert!(without_boolean.build_round_bezel_before_finger_cut(&spec, &limits).is_err());
}

#[test]
fn mode_zero_bezel_controls_preserve_recovered_values() {
    let mut params = bezel_style().bezel_parameters(&Limits::default()).unwrap();
    params.scale_percent = 120.;
    params.angle = 0.;
    params.seat_angle = 0.;
    let controls = params.mode_zero_controls(3.).unwrap();
    let expected = [([0.6,0.0], controls.reference), ([0.6,0.15], controls.seat_top),
        ([1.1,0.15], controls.chamfer_start), ([1.2,0.05], controls.chamfer_end),
        ([0.6,-0.12], controls.seat_end), ([0.45,-1.05], controls.bottom_inner),
        ([1.2,-1.05], controls.bottom_outer)];
    for (a,b) in expected { assert!((0..2).all(|i| (a[i]-b[i]).abs() < 1e-10)); }
    params.bezel_profile_curve = bezel_style().nurbs_curve("BezelEdgeCPT", &Limits::default()).unwrap();
    let archived = params.archived_mode_zero_controls(&Limits::default()).unwrap();
    assert!((archived.reference[0] - 0.2).abs() < 1e-10);
    params.bezel_type = 1;
    assert!(params.mode_zero_controls(3.).is_err());
    let under = params.mode_one_controls(3.).unwrap();
    for (expected, actual) in [([0.6, 0.0], under.reference), ([0.0, 0.15], under.seat_top),
        ([0.6, 0.15], under.chamfer_end), ([-0.15, -0.95], under.bottom_inner),
        ([0.6, -0.95], under.bottom_outer), ([0.0, -0.12], under.seat_end)] {
        assert!((0..2).all(|i| (expected[i] - actual[i]).abs() < 1e-10));
    }
    params.bezel_type = 0;
    assert!(params.mode_zero_controls(f64::NAN).is_err());
}

#[test]
fn bezel_radial_surface_combines_section_and_rational_outline() {
    use lamynus_core::{geometry::NurbsCurve, surface_kernel};
    use lamynus_exchange::matrix_style::bezel_radial_surface;
    let limits = Limits::default();
    let outline = bezel_style().nurbs_curve("BezelEdgeCPT", &limits).unwrap().unwrap();
    let section = NurbsCurve { degree: 1, poles: vec![[3.,0.,0.],[4.,0.,-2.]], weights: vec![1.,1.],
        knots: vec![0.,0.,1.,1.], domain: [0.,1.], periodic: false, reversed: false, seam: None };
    let surface = bezel_radial_surface(&section, &outline, &limits).unwrap();
    let point = surface_kernel::evaluate(&surface, 0.5, 0.5, &limits).unwrap();
    let xy = 7.0 / 6.0 * std::f64::consts::FRAC_1_SQRT_2;
    assert!((point[0]-xy).abs()<1e-9 && (point[1]-xy).abs()<1e-9 && (point[2]+1.).abs()<1e-9);
    let mut invalid = section;
    invalid.poles[0] = [0.,0.,0.];
    assert!(bezel_radial_surface(&invalid, &outline, &limits).is_err());
}

#[test]
fn bezel_fits_section_to_rail_endpoints_and_tangent() {
    use lamynus_core::{curve_ops, geometry::Curve};
    use lamynus_exchange::matrix_style::bezel_fit_section;
    let limits = Limits::default();
    let section = bezel_style().nurbs_curve("BezelEdgeCPT", &limits).unwrap().unwrap();
    let top = [3.,0.,1.];
    let bottom = [4.,0.,-2.];
    let fitted = bezel_fit_section(&section, top, bottom, [0.,1.,0.], &limits).unwrap();
    let curve = Curve::Nurbs(fitted.clone());
    for (t, expected) in [(0., top), (1., bottom)] {
        let actual = curve_ops::point_at(&curve, t, &limits).unwrap();
        assert!((0..3).all(|i| (actual[i]-expected[i]).abs() < 1e-9));
    }
    assert_eq!(fitted.weights, section.weights);
    assert!(bezel_fit_section(&section, top, top, [0.,1.,0.], &limits).is_err());
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn archived_flat_bezel_outer_face_hits_recorded_rail_starts() {
    use lamynus_core::{curve_ops, geometry::Curve, surface_kernel};
    let limits = Limits::default();
    let path = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\Bezels\Flat Small.mss");
    let params = MatrixStyle::read_file(path, &limits).unwrap().bezel_parameters(&limits).unwrap();
    let surface = params.archived_mode_zero_outer_face(&limits).unwrap();
    for (u, curve) in [(surface.domain[0][0], params.top_outer_curve.as_ref().unwrap()),
                       (surface.domain[0][1], params.bottom_outer_curve.as_ref().unwrap())] {
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            let expected = curve_ops::point_at(&Curve::Nurbs(curve.clone()), t, &limits).unwrap();
            let v = surface.domain[1][0] + t * (surface.domain[1][1] - surface.domain[1][0]);
            let actual = surface_kernel::evaluate(&surface, u, v, &limits).unwrap();
            assert!((0..3).all(|i| (actual[i]-expected[i]).abs() < 1e-7), "{actual:?} != {expected:?}");
        }
    }
    let profile_start = curve_ops::point_at(&Curve::Nurbs(params.bezel_profile_curve.clone().unwrap()), 0., &limits).unwrap();
    let diameter = 2. * profile_start[0].hypot(profile_start[1]);
    let spec = lamynus_core::gem::GemSpec::round(diameter, diameter * 0.65).unwrap();
    let mesh = params.build_round_bezel_mesh(&spec, &limits).unwrap();
    assert!(lamynus_core::settings::inspect_solid(&mesh).unwrap().volume_mm3 > 0.);
    for rail in [params.top_outer_curve.as_ref().unwrap(), params.bottom_outer_curve.as_ref().unwrap()] {
        let p = curve_ops::point_at(&Curve::Nurbs(rail.clone()), 0., &limits).unwrap();
        let r = p[0].hypot(p[1]);
        assert!(mesh.vertices.iter().any(|v| (v[0].hypot(v[1])-r).abs() < 1e-6 && (v[2]-p[2]).abs() < 1e-6));
    }
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn archived_under_bezel_outer_face_matches_saved_rails() {
    use lamynus_core::{curve_ops, geometry::Curve, surface_kernel};
    let limits = Limits::default();
    let directory = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles\Bezels\UnderBezels");
    let mut checked = 0;
    let mut built = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mss")) { continue; }
        let params = MatrixStyle::read_file(&path, &limits).unwrap().bezel_parameters(&limits).unwrap();
        let surface = params.archived_edge_outer_face(&limits).unwrap();
        for (u, curve) in [(surface.domain[0][0], params.top_outer_curve.as_ref().unwrap()),
                           (surface.domain[0][1], params.bottom_outer_curve.as_ref().unwrap())] {
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let expected = curve_ops::point_at(&Curve::Nurbs(curve.clone()), t, &limits).unwrap();
                let v = surface.domain[1][0] + t * (surface.domain[1][1] - surface.domain[1][0]);
                let actual = surface_kernel::evaluate(&surface, u, v, &limits).unwrap();
                assert!((0..3).all(|i| (actual[i]-expected[i]).abs() < 1e-7), "{}: {actual:?} != {expected:?}", path.display());
            }
        }
        {
            let start = curve_ops::point_at(&Curve::Nurbs(params.bezel_profile_curve.clone().unwrap()), 0., &limits).unwrap();
            let diameter = 2. * start.iter().map(|x| x*x).sum::<f64>().sqrt();
            let spec = lamynus_core::gem::GemSpec::round(diameter, diameter * 0.65).unwrap();
            let mut uncut = params.clone();
            uncut.boolean = false; // Test the body independently; preserve the original file and mode.
            let mesh = uncut.build_round_bezel_mesh(&spec, &limits)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            if params.boolean {
                assert!(params.build_round_bezel_mesh(&spec, &limits).is_err());
                let before_cut = params.build_round_bezel_before_finger_cut(&spec, &limits)
                    .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                assert_eq!(before_cut, mesh);
            }
            assert!(uncut.build_round_bezel_before_finger_cut(&spec, &limits).is_err());
            assert!(lamynus_core::settings::inspect_solid(&mesh).unwrap().volume_mm3 > 0.);
            for rail in [params.top_outer_curve.as_ref().unwrap(), params.bottom_outer_curve.as_ref().unwrap()] {
                for t in [0., 0.25, 0.5, 0.75] {
                    let point = curve_ops::point_at(&Curve::Nurbs(rail.clone()), t, &limits).unwrap();
                    let distance = mesh.vertices.iter().map(|vertex| (0..3).map(|i| (vertex[i]-point[i]).powi(2)).sum::<f64>().sqrt())
                        .fold(f64::INFINITY, f64::min);
                    assert!(distance < 0.1, "{}: rail distance {distance}", path.display());
                }
            }
            built += 1;
        }
        checked += 1;
    }
    assert!(checked > 0);
    assert!(built > 0);
}

#[test]
fn bezel_fields_can_be_updated_without_losing_other_fields() {
    let mut style = bezel_style();
    let original_edge = style.entries[3].clone();
    let original_other = style.entries[4].clone();
    let mut params = style.bezel_parameters(&Limits::default()).unwrap();
    assert_eq!(params.mode().unwrap(), lamynus_exchange::matrix_style::MatrixBezelMode::Bezel);
    assert_eq!(params.angle, -5.0);
    assert_eq!(params.scale_percent, 100.0);
    params.height = 2.0;
    params.boolean = false;
    style.set_bezel_parameters(&params, &Limits::default()).unwrap();
    let bytes = style.write(&Limits::default()).unwrap();
    let reopened = MatrixStyle::read(&bytes, &Limits::default()).unwrap();
    assert_eq!(reopened.bezel_parameters(&Limits::default()).unwrap(), params);
    assert_eq!(reopened.entries[3], original_edge);
    assert_eq!(reopened.entries[4], original_other);
    let before = style.clone();
    params.height = f64::NAN;
    assert!(style.set_bezel_parameters(&params, &Limits::default()).is_err());
    assert_eq!(style, before);
}

#[test]
fn style_roundtrip_preserves_typed_values_and_unicode_keys() {
    let style = MatrixStyle {
        entries: vec![
            StyleEntry { name: "StyleSheet_Description".into(), value_type: 9, value: string_value("Đá quý") },
            StyleEntry { name: "Height".into(), value_type: 3, value: 1.25_f64.to_le_bytes().to_vec() },
            StyleEntry { name: "Count".into(), value_type: 2, value: 4_i32.to_le_bytes().to_vec() },
        ],
    };
    let bytes = style.write(&Limits::default()).unwrap();
    assert_eq!(MatrixStyle::read(&bytes, &Limits::default()).unwrap(), style);
    assert_eq!(MatrixStyle::read(&bytes, &Limits::default()).unwrap().write(&Limits::default()).unwrap(), bytes);
    let mut changed = MatrixStyle::read(&bytes, &Limits::default()).unwrap();
    assert_eq!(changed.double("Height").unwrap(), Some(1.25));
    changed.set_double("Height", 2.5).unwrap();
    assert!(changed.set_double("Count", 2.5).is_err());
    assert!(changed.set_double("Height", f64::NAN).is_err());
    let changed_bytes = changed.write(&Limits::default()).unwrap();
    let changed = MatrixStyle::read(&changed_bytes, &Limits::default()).unwrap();
    assert_eq!(changed.double("Height").unwrap(), Some(2.5));
    assert_eq!(changed.entries[0], style.entries[0]);
    assert_eq!(changed.entries[2], style.entries[2]);
}

#[test]
fn style_rejects_corruption_truncation_and_excessive_counts() {
    let style = MatrixStyle {
        entries: vec![StyleEntry { name: "Height".into(), value_type: 3, value: 1.25_f64.to_le_bytes().to_vec() }],
    };
    let bytes = style.write(&Limits::default()).unwrap();
    for end in 0..bytes.len() {
        assert!(MatrixStyle::read(&bytes[..end], &Limits::default()).is_err());
    }
    let mut corrupted = bytes.clone();
    corrupted[55] ^= 1;
    assert!(MatrixStyle::read(&corrupted, &Limits::default()).is_err());
    let mut limits = Limits::default();
    limits.max_objects = 0;
    assert!(MatrixStyle::read(&bytes, &limits).is_err());
    assert!(style.write(&limits).is_err());
}

#[test]
fn bezel_style_exposes_all_profile_curves_and_preserves_unchanged_bytes() {
    let limits = Limits::default();
    let mut style = bezel_style();
    for name in ["GalleryProfileCPT", "BezelProfile", "BezelTopOuter", "BezelBottomOuter"] {
        style.entries.push(StyleEntry { name: name.into(), value_type: 15, value: quarter_circle_value() });
    }
    let original = style.write(&limits).unwrap();
    let mut params = style.bezel_parameters(&limits).unwrap();
    assert!(params.gallery_profile_curve.is_some() && params.bezel_profile_curve.is_some());
    assert!(params.top_outer_curve.is_some() && params.bottom_outer_curve.is_some());
    style.set_bezel_parameters(&params, &limits).unwrap();
    assert_eq!(style.write(&limits).unwrap(), original);
    params.gallery_profile_curve.as_mut().unwrap().poles[0][0] += 0.25;
    style.set_bezel_parameters(&params, &limits).unwrap();
    let reopened = MatrixStyle::read(&style.write(&limits).unwrap(), &limits).unwrap();
    assert_eq!(reopened.bezel_parameters(&limits).unwrap(), params);
    let old = MatrixStyle::read(&original, &limits).unwrap();
    for (before, after) in old.entries.iter().zip(&reopened.entries) {
        if before.name != "GalleryProfileCPT" { assert_eq!(before, after); }
    }
    let before = style.clone();
    params.bottom_outer_curve = None;
    assert!(style.set_bezel_parameters(&params, &limits).is_err());
    assert_eq!(style, before);
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn installed_matrix_style_archives_roundtrip_byte_for_byte() {
    fn files(path: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for item in std::fs::read_dir(path).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() { files(&path, out); }
            else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mss")) { out.push(path); }
        }
    }
    let root = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles");
    let mut paths = Vec::new();
    files(root, &mut paths);
    assert!(!paths.is_empty());
    let mut bezels = 0;
    let mut curves = 0;
    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let style = MatrixStyle::read(&bytes, &Limits::default())
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        for entry in &style.entries {
            if entry.value_type == 15 {
                curves += 1;
                style.nurbs_curve(&entry.name, &Limits::default())
                    .unwrap_or_else(|error| panic!("{}: {}: {error:?}", path.display(), entry.name));
            }
        }
        assert_eq!(style.write(&Limits::default()).unwrap(), bytes, "{}", path.display());
        if path.components().any(|part| part.as_os_str().eq_ignore_ascii_case("Bezels"))
            && style.entries.iter().any(|entry| entry.name == "StyleSheet_Bezel")
        {
            bezels += 1;
            let params = style.bezel_parameters(&Limits::default())
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            use lamynus_exchange::matrix_style::MatrixBezelMode;
            let expected = if path.components().any(|part| part.as_os_str().eq_ignore_ascii_case("GalleryBezels")) { MatrixBezelMode::GalleryRail }
                else if path.components().any(|part| part.as_os_str().eq_ignore_ascii_case("UnderBezels")) { MatrixBezelMode::UnderBezel }
                else { MatrixBezelMode::Bezel };
            assert_eq!(params.mode().unwrap(), expected, "{}", path.display());
            assert!(params.bezel_profile_curve.is_some(), "{}", path.display());
            assert!(params.top_outer_curve.is_some() && params.bottom_outer_curve.is_some(), "{}", path.display());
            if expected == MatrixBezelMode::GalleryRail { assert!(params.gallery_profile_curve.is_some()); }
            else { assert!(params.edge_curve.is_some()); }
            assert_eq!(MatrixStyle::read_file(&path, &Limits::default()).unwrap(), style);
            let mut unchanged = style.clone();
            unchanged.set_bezel_parameters(&params, &Limits::default()).unwrap();
            assert_eq!(unchanged.write(&Limits::default()).unwrap(), bytes, "{}", path.display());
            let mut edited_params = params;
            edited_params.height += 0.125;
            let mut edited = style.clone();
            edited.set_bezel_parameters(&edited_params, &Limits::default()).unwrap();
            let encoded = edited.write(&Limits::default()).unwrap();
            let decoded = MatrixStyle::read(&encoded, &Limits::default()).unwrap();
            assert_eq!(decoded.bezel_parameters(&Limits::default()).unwrap(), edited_params, "{}", path.display());
            for (old, new) in style.entries.iter().zip(&decoded.entries) {
                if old.name != "BezelHeight" { assert_eq!(old, new, "{}: {}", path.display(), old.name); }
            }
        }
    }
    assert!(bezels > 0);
    eprintln!("checked {bezels} bezel styles and {curves} NURBS fields");
}

#[test]
fn style_string_decoding_checks_utf16_budget_and_payload() {
    let mut style = MatrixStyle { entries: vec![StyleEntry {
        name: "Description".into(), value_type: 9, value: string_value("Đá quý"),
    }] };
    assert_eq!(style.string("Description", &Limits::default()).unwrap().as_deref(), Some("Đá quý"));
    let mut limits = Limits::default(); limits.max_name_bytes = 2;
    assert!(style.string("Description", &limits).is_err());
    *style.entries[0].value.last_mut().unwrap() = 1;
    assert!(style.string("Description", &Limits::default()).is_err());
}
