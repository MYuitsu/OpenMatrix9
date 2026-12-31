// SPDX-License-Identifier: LGPL-2.1-or-later
//! Menu-binding acceptance for `LAMYNUS-L2-03-16`: one stable command ID per documented
//! Curve Tools command, the authored icon of that row, and parity between the Curve menu
//! label and the documented Matrix command script. A row may never be reachable from only
//! one entry point, and the icon palette may never map a row to a different command.
use lamynus_app::{
    curve_menu::{self, BindingState},
    icons, menu_catalog,
    session::{Controller, InvocationOrigin},
};
use lamynus_core::{Error, budget::Limits, model::Document};

#[cfg(feature = "occt-brep")]
#[test]
fn running_curve_menu_commands_retain_their_actual_feature() {
    use lamynus_core::{geometry::Geometry, model::Entity};
    let mut doc = Document::new("curve completion routing");
    let mut ids = Vec::new();
    for y in [0., 5., 10.] {
        let curve = lamynus_core::curve_build::polyline(&[[0., y, 0.], [10., y, 0.]]).unwrap();
        let entity = Entity::new("curve", Geometry::Curve(curve), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    for point in [[0., 0., 1.], [5., 5., 1.], [10., 0., 1.], [15., 5., 1.]] {
        let entity = Entity::new("point", Geometry::Point(point), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let surface = lamynus_core::surface_kernel::plane(
        [-20., -20., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        40.,
        40.,
        &Limits::default(),
    )
    .unwrap();
    let entity = Entity::new("surface", Geometry::Surface(surface), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    for (start, end) in [([0., 0., 0.], [5., 0., 0.]), ([5., 0., 0.], [10., 0., 0.])] {
        let entity = Entity::new(
            "connected",
            Geometry::Curve(lamynus_core::geometry::Curve::Line {
                start,
                end,
                domain: [0., 1.],
            }),
            None,
        );
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let cylinder = lamynus_core::surface_kernel::cylinder(
        [0., 0., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        10.,
        20.,
        &Limits::default(),
    )
    .unwrap();
    let entity = Entity::new("sideways cylinder", Geometry::Surface(cylinder), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    let brep = lamynus_kernel::creation::primitive(
        lamynus_kernel::creation::Primitive::Box {
            x_mm: 10.,
            y_mm: 20.,
            z_mm: 30.,
        },
        lamynus_kernel::creation::DEFAULT_DEFLECTION_MM,
        &Limits::default(),
    )
    .unwrap();
    let entity = Entity::new("box", paired::body(brep), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    let mesh = lamynus_core::geometry::Mesh {
        vertices: vec![
            [-20., -20., 0.],
            [20., -20., 0.],
            [20., 20., 0.],
            [-20., 20., 0.],
        ],
        faces: vec![vec![0, 1, 2], vec![0, 2, 3]],
        normals: vec![[0., 0., 1.]; 4],
        colors: vec![],
        corner_uvs: vec![],
    };
    let entity = Entity::new("mesh", Geometry::Mesh(mesh), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    for x in [2., 7.] {
        let curve = lamynus_core::curve_build::polyline(&[[x, -5., 0.], [x, 15., 0.]]).unwrap();
        let entity = Entity::new("crossing", Geometry::Curve(curve), None);
        ids.push(entity.id);
        doc.entities.insert(entity.id, entity);
    }
    let cylinder = lamynus_core::surface_kernel::cylinder(
        [0., 0., -10.],
        [1., 0., 0.],
        [0., 1., 0.],
        10.,
        20.,
        &Limits::default(),
    )
    .unwrap();
    let entity = Entity::new("cylinder", Geometry::Surface(cylinder), None);
    ids.push(entity.id);
    doc.entities.insert(entity.id, entity);
    let selections: &[&[usize]] = &[
        &[],
        &[0],
        &[0, 1],
        &[0, 1, 2],
        &[3, 4],
        &[3, 4, 5, 6],
        &[7],
        &[0, 7],
        &[0, 1, 7],
        &[7, 3, 4, 5, 6],
        &[12],
        &[12, 3, 4, 5],
        &[0, 1, 13, 14],
        &[15],
        &[8, 9],
        &[10],
        &[11],
    ];
    let mut running = Vec::new();
    let mut immediate = Vec::new();
    let mut missing_fixture = Vec::new();
    for binding in curve_menu::BINDINGS {
        let mut started = false;
        for selection in selections {
            let mut controller = paired::controller(doc.clone(), Limits::default()).unwrap();
            controller
                .select_objects(&selection.iter().map(|&i| ids[i]).collect::<Vec<_>>())
                .unwrap();
            if binding.feature == "LAMYNUS-CURVE-040" {
                // DupEdge consumes explicit subedges with native provenance,
                // not every display edge of an arbitrary legacy BRep fixture.
                controller.submit("Box 4 5 6").unwrap();
                let entity = controller.document().entities.values().find(|e| e.label == "Box").unwrap();
                let Geometry::Brep(shape) = &entity.geometry else { panic!("box"); };
                controller.select_subobject(entity.id, lamynus_scene::scene::Subelement::BrepEdge(shape.topology().edges[0])).unwrap();
            }
            if binding.feature == "LAMYNUS-CURVE-054" {
                controller.submit("Box 4 5 6").unwrap();
                let id = controller.document().entities.values().find(|e| e.label == "Box").unwrap().id;
                controller.select_objects(&[id]).unwrap();
            }
            if controller
                .dispatch(binding.feature, InvocationOrigin::Menu)
                .is_ok()
            {
                started = true;
                if controller.is_running() {
                    assert_eq!(
                        controller.running_feature(),
                        Some(binding.feature),
                        "{}",
                        binding.label
                    );
                    running.push(binding.label);
                } else {
                    immediate.push(binding.label);
                }
                break;
            }
        }
        if !started {
            missing_fixture.push(binding.label);
        }
    }
    eprintln!("running={running:?} immediate={immediate:?} missing_fixture={missing_fixture:?}");
    assert!(
        missing_fixture.is_empty(),
        "missing usable fixtures: {missing_fixture:?}"
    );
    assert!(
        running.len() >= 30,
        "unexpected loss of running Curve sessions"
    );
}

#[test]
fn every_documented_curve_menu_row_has_one_stable_id_and_icon() {
    assert_eq!(curve_menu::BINDINGS.len(), 58);
    assert_eq!(menu_catalog::CURVE.len(), 58);
    let mut l3 = std::collections::BTreeSet::new();
    let mut features = std::collections::BTreeSet::new();
    let mut labels = std::collections::BTreeSet::new();
    let mut icons_seen = std::collections::BTreeSet::new();
    for (index, binding) in curve_menu::BINDINGS.iter().enumerate() {
        assert!(l3.insert(binding.l3_id), "duplicate L3 {}", binding.l3_id);
        assert!(
            features.insert(binding.feature),
            "duplicate feature {}",
            binding.feature
        );
        assert!(
            labels.insert(binding.label.to_ascii_lowercase()),
            "duplicate label {}",
            binding.label
        );
        assert!(
            icons_seen.insert(binding.icon),
            "duplicate icon {}",
            binding.icon
        );
        assert_eq!(
            binding.l3_id,
            format!("LAMYNUS-L3-03-16-{:03}", index + 1),
            "L3 order"
        );
        // The Curve top menu is the authored layout.json list, in that exact order.
        assert_eq!(menu_catalog::CURVE[index], binding.icon, "menu order");
        assert!(
            menu_catalog::CURVE.contains(&binding.icon),
            "{} is not in the authored Curve palette",
            binding.icon
        );
        // The icon palette and the menu row must name the same command.
        assert_eq!(
            icons::feature_for(binding.icon),
            Some(binding.feature),
            "{} palette feature",
            binding.icon
        );
        assert_eq!(
            curve_menu::by_l3(binding.l3_id).map(|row| row.feature),
            Some(binding.feature)
        );
        assert_eq!(
            curve_menu::by_icon(binding.icon).map(|row| row.feature),
            Some(binding.feature)
        );
        assert_eq!(
            curve_menu::by_feature(binding.feature).map(|row| row.l3_id),
            Some(binding.l3_id)
        );
        assert_eq!(
            curve_menu::by_label(binding.label).map(|row| row.feature),
            Some(binding.feature)
        );
        assert!(!binding.label.is_empty());
        assert!(!binding.source_command.is_empty());
        assert!(!binding.owner.is_empty());
    }
    assert_eq!(l3.len(), 58);
    assert_eq!(features.len(), 58);
}

#[test]
fn every_row_dispatches_to_its_session() {
    for binding in curve_menu::BINDINGS {
        assert_eq!(
            binding.state,
            BindingState::Implemented,
            "{}",
            binding.l3_id
        );
        assert!(binding.enabled(), "{}", binding.l3_id);
        assert_eq!(binding.disabled_reason, "", "{}", binding.l3_id);
        assert!(
            Controller::availability(binding.feature).is_ok(),
            "{}",
            binding.feature
        );
        assert!(curve_menu::enabled(binding.feature));
        assert_eq!(curve_menu::disabled_reason(binding.feature), None);
    }
}

/// The menu button and the command line both enter through `dispatch`, so a feature that
/// `availability` accepts must also have a real dispatch arm. A fresh controller per row
/// keeps one row's pending session from masking the next row's wiring.
#[test]
fn every_row_reaches_the_dispatch_entry_from_the_menu() {
    for binding in curve_menu::BINDINGS {
        let mut controller =
            Controller::new(Document::new("curve menu dispatch"), Limits::default()).unwrap();
        if let Err(Error::Unsupported(reason)) =
            controller.dispatch(binding.feature, InvocationOrigin::Menu)
        {
            panic!("{}: {reason}", binding.feature);
        }
    }
}

/// `(menu label, stable feature id, documented Matrix script, script feature)`.
///
/// The label is what the Curve menu shows and what a user can type; the script is the
/// Matrix8 command the row is documented from. The two builder rows share a documented
/// script with their plain row (`_Crv2View`, `_Sketch _OnMesh`), so their script resolves
/// to the plain feature while the visible label resolves to the builder row.
type DocumentedRow = (&'static str, &'static str, &'static str, &'static str);
const DOCUMENTED: [DocumentedRow; 58] = [
    ("PolyLine", "LAMYNUS-CURVE-001", "Polyline", "LAMYNUS-CURVE-001"),
    ("Line", "LAMYNUS-CURVE-002", "Line", "LAMYNUS-CURVE-002"),
    (
        "Interp Curve",
        "LAMYNUS-CURVE-003",
        "InterpCrv",
        "LAMYNUS-CURVE-003",
    ),
    ("Rectangle", "LAMYNUS-CURVE-004", "Rectangle", "LAMYNUS-CURVE-004"),
    ("Circle", "LAMYNUS-CURVE-005", "Circle", "LAMYNUS-CURVE-005"),
    ("Ellipse", "LAMYNUS-CURVE-006", "Ellipse", "LAMYNUS-CURVE-006"),
    ("Arc", "LAMYNUS-CURVE-007", "Arc", "LAMYNUS-CURVE-007"),
    (
        "Arc Direction",
        "LAMYNUS-CURVE-008",
        "Arc_StartPoint",
        "LAMYNUS-CURVE-008",
    ),
    ("Rebuild", "LAMYNUS-CURVE-009", "Rebuild", "LAMYNUS-CURVE-009"),
    (
        "Refit to Tolerance",
        "LAMYNUS-CURVE-010",
        "FitCrv",
        "LAMYNUS-CURVE-010",
    ),
    (
        "Quick Curve Blend",
        "LAMYNUS-CURVE-011",
        "Blend",
        "LAMYNUS-CURVE-011",
    ),
    (
        "Adjustable Curve Blend",
        "LAMYNUS-CURVE-012",
        "BlendCrv",
        "LAMYNUS-CURVE-012",
    ),
    (
        "Curve from 2 Views",
        "LAMYNUS-CURVE-013",
        "Crv2View",
        "LAMYNUS-CURVE-013",
    ),
    (
        "Curve 2 Views with History",
        "LAMYNUS-CURVE-014",
        "Crv2View",
        "LAMYNUS-CURVE-013",
    ),
    ("Pullback", "LAMYNUS-CURVE-015", "Pull", "LAMYNUS-CURVE-015"),
    ("Project", "LAMYNUS-CURVE-016", "Project", "LAMYNUS-CURVE-016"),
    (
        "Intersection",
        "LAMYNUS-CURVE-017",
        "Intersect",
        "LAMYNUS-CURVE-017",
    ),
    ("Offset Curve", "LAMYNUS-CURVE-018", "Offset", "LAMYNUS-CURVE-018"),
    (
        "Offset Curve on Surface",
        "LAMYNUS-CURVE-020",
        "OffsetCrvOnSrf",
        "LAMYNUS-CURVE-020",
    ),
    (
        "Extract Isocurve",
        "LAMYNUS-CURVE-019",
        "ExtractIsocurve",
        "LAMYNUS-CURVE-019",
    ),
    ("Fillet Curves", "LAMYNUS-CURVE-021", "Fillet", "LAMYNUS-CURVE-021"),
    (
        "Fillet Corners",
        "LAMYNUS-CURVE-023",
        "FilletCorners",
        "LAMYNUS-CURVE-023",
    ),
    (
        "Chamfer Curves",
        "LAMYNUS-CURVE-022",
        "Chamfer",
        "LAMYNUS-CURVE-022",
    ),
    (
        "Create UV Curves",
        "LAMYNUS-CURVE-025",
        "CreateUVCrv",
        "LAMYNUS-CURVE-025",
    ),
    (
        "Apply UV Curves",
        "LAMYNUS-CURVE-024",
        "ApplyCrv",
        "LAMYNUS-CURVE-024",
    ),
    (
        "Through Points",
        "LAMYNUS-CURVE-026",
        "CurveThroughPt",
        "LAMYNUS-CURVE-026",
    ),
    ("Extend Curve", "LAMYNUS-CURVE-027", "Extend", "LAMYNUS-CURVE-027"),
    ("Polygon", "LAMYNUS-CURVE-028", "Polygon", "LAMYNUS-CURVE-028"),
    ("Spiral", "LAMYNUS-CURVE-029", "Spiral", "LAMYNUS-CURVE-029"),
    ("Helix", "LAMYNUS-CURVE-030", "Helix", "LAMYNUS-CURVE-030"),
    ("Point", "LAMYNUS-CURVE-034", "Point", "LAMYNUS-CURVE-034"),
    (
        "Mark Curve Start",
        "LAMYNUS-CURVE-033",
        "CrvStart",
        "LAMYNUS-CURVE-033",
    ),
    ("Mark Curve End", "LAMYNUS-CURVE-032", "CrvEnd", "LAMYNUS-CURVE-032"),
    (
        "Adjust Closed Curve Seam",
        "LAMYNUS-CURVE-031",
        "CrvSeam",
        "LAMYNUS-CURVE-031",
    ),
    (
        "Continue Interpolated Curve",
        "LAMYNUS-CURVE-035",
        "ContinueInterpCrv",
        "LAMYNUS-CURVE-035",
    ),
    ("Divide Curve", "LAMYNUS-CURVE-036", "Divide", "LAMYNUS-CURVE-036"),
    (
        "Curve Boolean",
        "LAMYNUS-CURVE-037",
        "CurveBoolean",
        "LAMYNUS-CURVE-037",
    ),
    (
        "Tween Curves",
        "LAMYNUS-CURVE-038",
        "TweenCurves",
        "LAMYNUS-CURVE-038",
    ),
    (
        "Duplicate Edge",
        "LAMYNUS-CURVE-040",
        "DupEdge",
        "LAMYNUS-CURVE-040",
    ),
    (
        "Duplicate Border",
        "LAMYNUS-CURVE-039",
        "DupBorder",
        "LAMYNUS-CURVE-039",
    ),
    ("Curve", "LAMYNUS-CURVE-042", "Curve", "LAMYNUS-CURVE-042"),
    (
        "Continue Control Point Curve",
        "LAMYNUS-CURVE-041",
        "ContinueCurve",
        "LAMYNUS-CURVE-041",
    ),
    (
        "Extract Angle Isocurve",
        "LAMYNUS-CURVE-044",
        "gvExtractIsocurve",
        "LAMYNUS-CURVE-044",
    ),
    (
        "Cross Section Profiles",
        "LAMYNUS-CURVE-043",
        "CSec",
        "LAMYNUS-CURVE-043",
    ),
    ("Sketch", "LAMYNUS-CURVE-045", "Sketch", "LAMYNUS-CURVE-045"),
    (
        "Sketch on Surface",
        "LAMYNUS-CURVE-046",
        "SketchOnSurface",
        "LAMYNUS-CURVE-046",
    ),
    (
        "Sketch on Mesh",
        "LAMYNUS-CURVE-049",
        "SketchOnMesh",
        "LAMYNUS-CURVE-049",
    ),
    (
        "Polyline on Surface",
        "LAMYNUS-CURVE-048",
        "PolylineOnSurface",
        "LAMYNUS-CURVE-048",
    ),
    (
        "Interp Curve on Surface",
        "LAMYNUS-CURVE-047",
        "InterpCrvOnSrf",
        "LAMYNUS-CURVE-047",
    ),
    (
        "Curve to Lines",
        "LAMYNUS-CURVE-050",
        "Convert",
        "LAMYNUS-CURVE-050",
    ),
    ("Section", "LAMYNUS-CURVE-051", "Section", "LAMYNUS-CURVE-051"),
    ("Match", "LAMYNUS-CURVE-052", "Match", "LAMYNUS-CURVE-052"),
    ("Silhouette", "LAMYNUS-CURVE-053", "Silhouette", "LAMYNUS-CURVE-053"),
    (
        "Extract Wire Frame",
        "LAMYNUS-CURVE-054",
        "ExtractWireframe",
        "LAMYNUS-CURVE-054",
    ),
    ("Soft Edit", "LAMYNUS-CURVE-055", "SoftEditCrv", "LAMYNUS-CURVE-055"),
    (
        "Offset Normal to Surface",
        "LAMYNUS-CURVE-057",
        "OffsetNormal",
        "LAMYNUS-CURVE-057",
    ),
    ("Arc Blend", "LAMYNUS-CURVE-056", "ArcBlend", "LAMYNUS-CURVE-056"),
    (
        "Intersect Two Sets",
        "LAMYNUS-CURVE-058",
        "IntersectTwoSets",
        "LAMYNUS-CURVE-058",
    ),
];

#[test]
fn menu_label_and_documented_script_resolve_to_the_same_command() {
    for (label, feature, script, script_feature) in DOCUMENTED {
        let binding = curve_menu::by_label(label).unwrap_or_else(|| panic!("no row for {label}"));
        assert_eq!(binding.feature, feature, "row feature for {label}");
        assert_eq!(
            Controller::resolve_alias(label),
            Some(feature),
            "typing the menu label {label}"
        );
        assert_eq!(
            Controller::resolve_alias(script),
            Some(script_feature),
            "documented script {script}"
        );
        assert!(
            Controller::availability(binding.feature).is_ok(),
            "{}",
            binding.feature
        );
    }
}

#[test]
fn line_and_point_commands_still_create_geometry_through_the_same_ids() {
    let mut controller = Controller::new(Document::new("curve menu"), Limits::default()).unwrap();
    controller.submit("Line").unwrap();
    controller.submit("0,0,0").unwrap();
    controller.submit("3,4,0").unwrap();
    assert_eq!(controller.document().entities.len(), 1);
    let undo = controller.coordinator().undo_len();
    assert_eq!(undo, 1);
    controller.submit("Point").unwrap();
    controller.submit("1,2,3").unwrap();
    assert_eq!(controller.document().entities.len(), 2);
    assert_eq!(controller.coordinator().undo_len(), 2);
}

#[path = "common/paired.rs"]
mod paired;
