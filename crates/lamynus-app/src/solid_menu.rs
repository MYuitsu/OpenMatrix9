// SPDX-License-Identifier: LGPL-2.1-or-later
//! Solid menu binding catalogue (`LAMYNUS-L2-03-18`). One row per documented Solid Tools
//! command. A row is enabled only when its owning kernel service and command adapter are
//! both present; otherwise the menu keeps the authored icon and shows the exact reason.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingState {
    Implemented,
    SessionMissing,
    OwnerMissing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolidMenuBinding {
    pub l3_id: &'static str,
    pub label: &'static str,
    pub source_command: &'static str,
    pub icon: &'static str,
    pub feature: &'static str,
    pub owner: &'static str,
    pub state: BindingState,
    pub reason: &'static str,
}

impl SolidMenuBinding {
    pub fn enabled(&self) -> bool {
        matches!(self.state, BindingState::Implemented)
    }
}

#[allow(clippy::too_many_arguments)]
const fn row(
    l3_id: &'static str,
    label: &'static str,
    source_command: &'static str,
    icon: &'static str,
    feature: &'static str,
    owner: &'static str,
    state: BindingState,
    reason: &'static str,
) -> SolidMenuBinding {
    SolidMenuBinding {
        l3_id,
        label,
        source_command,
        icon,
        feature,
        owner,
        state,
        reason,
    }
}

use BindingState::Implemented;

pub const BINDINGS: [SolidMenuBinding; 21] = [
    row(
        "LAMYNUS-L3-03-18-001",
        "Boolean Union",
        "Boolean Union",
        "SolidUnion",
        "LAMYNUS-SOLID-003",
        "LAMYNUS-L3-01-10-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-002",
        "Boolean Difference",
        "Boolean Difference",
        "SolidDifference",
        "LAMYNUS-SOLID-001",
        "LAMYNUS-L3-01-10-002",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-003",
        "Boolean Intersection",
        "Boolean Intersection",
        "SolidIntersection",
        "LAMYNUS-SOLID-002",
        "LAMYNUS-L3-01-10-003",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-004",
        "Boolean Two Objects",
        "Boolean Two Objects",
        "SolidBooleanTwoObjects",
        "LAMYNUS-SOLID-004",
        "LAMYNUS-L3-01-10-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-005",
        "Cap Planar",
        "Cap Planar",
        "SolidCapPlanarHoles",
        "LAMYNUS-SOLID-005",
        "LAMYNUS-L3-01-10-005",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-006",
        "Extract Surface",
        "Extract Surface",
        "SolidExtractSurface",
        "LAMYNUS-SOLID-006",
        "LAMYNUS-L3-01-10-008",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-007",
        "Fillet Edge",
        "Fillet Edge",
        "SolidFilletEdgeFilletEdge",
        "LAMYNUS-SOLID-007",
        "LAMYNUS-L3-01-10-006",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-008",
        "Text",
        "Text",
        "SolidText",
        "LAMYNUS-SOLID-008",
        "LAMYNUS-L3-01-09-009",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-009",
        "Extrude Curve Straight",
        "Extrude Curve Straight",
        "SolidExtrudePlanarCurveStraight",
        "LAMYNUS-SOLID-009",
        "LAMYNUS-L3-01-09-002",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-010",
        "Solid Extrude All",
        "Solid Extrude All",
        "SolidGVDAllExtrude",
        "LAMYNUS-SOLID-010",
        "LAMYNUS-L3-01-09-002",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-011",
        "Pipe",
        "Pipe",
        "SolidPipe",
        "LAMYNUS-SOLID-011",
        "LAMYNUS-L3-01-09-004",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-012",
        "Box",
        "Box",
        "SolidBoxCornertoCornerHeight",
        "LAMYNUS-SOLID-012",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-013",
        "Sphere",
        "Sphere",
        "SolidSphereCenterRadius",
        "LAMYNUS-SOLID-014",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-014",
        "Ellipsoid",
        "Ellipsoid",
        "SolidEllipsoidFromCenter",
        "LAMYNUS-SOLID-013",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-015",
        "Torus",
        "Torus",
        "SolidTorus",
        "LAMYNUS-SOLID-015",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-016",
        "Cylinder",
        "Cylinder",
        "SolidCylinder",
        "LAMYNUS-SOLID-016",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-017",
        "Tube",
        "Tube",
        "SolidTube",
        "LAMYNUS-SOLID-017",
        "LAMYNUS-L3-01-09-004",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-018",
        "Pyramid",
        "Pyramid",
        "SolidPyramid",
        "LAMYNUS-SOLID-018",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-019",
        "Cone",
        "Cone",
        "SolidCone",
        "LAMYNUS-SOLID-019",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-020",
        "Truncated Cone",
        "Truncated Cone",
        "SolidTruncatedCone",
        "LAMYNUS-SOLID-020",
        "LAMYNUS-L3-01-09-001",
        Implemented,
        "",
    ),
    row(
        "LAMYNUS-L3-03-18-021",
        "Shell",
        "Shell",
        "SolidShell",
        "LAMYNUS-SOLID-029",
        "LAMYNUS-L3-01-10-007",
        Implemented,
        "",
    ),
];

pub fn by_feature(feature: &str) -> Option<&'static SolidMenuBinding> {
    BINDINGS.iter().find(|binding| binding.feature == feature)
}

pub fn enabled(feature: &str) -> bool {
    by_feature(feature).is_some_and(SolidMenuBinding::enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_solid_command_has_one_binding_and_a_visible_reason() {
        assert_eq!(BINDINGS.len(), 21);
        let mut features = std::collections::BTreeSet::new();
        for binding in &BINDINGS {
            assert!(features.insert(binding.feature));
            assert!(binding.l3_id.starts_with("LAMYNUS-L3-03-18-"));
            assert!(!binding.owner.is_empty());
            if binding.enabled() {
                assert!(binding.reason.is_empty());
            } else {
                assert!(!binding.reason.is_empty());
            }
        }
        assert!(by_feature("LAMYNUS-SOLID-003").unwrap().enabled());
        assert!(by_feature("LAMYNUS-SOLID-008").unwrap().enabled());
        assert!(by_feature("LAMYNUS-SOLID-029").unwrap().enabled());
    }

    #[test]
    fn recovered_commands_stay_after_the_documented_solid_rows() {
        let menu = crate::menu_catalog::SOLID;
        let pt_on = menu.iter().position(|key| *key == "SolidPtOn").unwrap();
        assert_eq!(pt_on, 29, "the documented menu has thirty icons");
        assert_eq!(
            &menu[pt_on + 1..pt_on + 3],
            &["SolidBooleanSplit", "SolidCreateSolid"]
        );
    }

    /// Keep Pipe at index 10 when the twenty-command page reflows into five columns.
    #[test]
    fn solid_page_one_keeps_pipe_at_index_ten() {
        let page = &crate::menu_catalog::SOLID[..20];
        assert_eq!(
            &page[..10],
            &[
                "SolidUnion",
                "SolidDifference",
                "SolidIntersection",
                "SolidBooleanTwoObjects",
                "SolidCapPlanarHoles",
                "SolidExtractSurface",
                "SolidFilletEdgeFilletEdge",
                "SolidText",
                "SolidExtrudePlanarCurveStraight",
                "SolidGVDAllExtrude",
            ]
        );
        assert_eq!(
            &page[10..],
            &[
                "SolidPipe",
                "SolidBoxCornertoCornerHeight",
                "SolidSphereCenterRadius",
                "SolidEllipsoidFromCenter",
                "SolidTorus",
                "SolidCylinder",
                "SolidTube",
                "SolidPyramid",
                "SolidCone",
                "SolidTruncatedCone",
            ]
        );
    }

    /// The authored Solid palette in dispatch order: the icon, the command the palette
    /// must hand to dispatch, and the feature the command resolves to at runtime (empty
    /// when the documented row has no owner and must stay visible but disabled).
    /// Variant icons keep their own mode command; `SolidPtOn` is the Transform row's
    /// documented command and stays disabled with that row's reason.
    const DOCUMENTED_ICONS: [(&str, &str, &str); 43] = [
        ("SolidUnion", "LAMYNUS-SOLID-003", "LAMYNUS-SOLID-003"),
        ("SolidDifference", "LAMYNUS-SOLID-001", "LAMYNUS-SOLID-001"),
        ("SolidIntersection", "LAMYNUS-SOLID-002", "LAMYNUS-SOLID-002"),
        ("SolidBooleanTwoObjects", "LAMYNUS-SOLID-004", "LAMYNUS-SOLID-004"),
        ("SolidCapPlanarHoles", "LAMYNUS-SOLID-005", "LAMYNUS-SOLID-005"),
        ("SolidExtractSurface", "LAMYNUS-SOLID-006", "LAMYNUS-SOLID-006"),
        (
            "SolidFilletEdgeFilletEdge",
            "LAMYNUS-SOLID-007",
            "LAMYNUS-SOLID-007",
        ),
        ("SolidText", "LAMYNUS-SOLID-008", "LAMYNUS-SOLID-008"),
        (
            "SolidExtrudePlanarCurveStraight",
            "LAMYNUS-SOLID-009",
            "LAMYNUS-SOLID-009",
        ),
        ("SolidGVDAllExtrude", "LAMYNUS-SOLID-010", "LAMYNUS-SOLID-010"),
        ("SolidPipe", "LAMYNUS-SOLID-011", "LAMYNUS-SOLID-011"),
        (
            "SolidBoxCornertoCornerHeight",
            "LAMYNUS-SOLID-012",
            "LAMYNUS-SOLID-012",
        ),
        ("SolidSphereCenterRadius", "LAMYNUS-SOLID-014", "LAMYNUS-SOLID-014"),
        ("SolidEllipsoidFromCenter", "LAMYNUS-SOLID-013", "LAMYNUS-SOLID-013"),
        ("SolidTorus", "LAMYNUS-SOLID-015", "LAMYNUS-SOLID-015"),
        ("SolidCylinder", "LAMYNUS-SOLID-016", "LAMYNUS-SOLID-016"),
        ("SolidTube", "LAMYNUS-SOLID-017", "LAMYNUS-SOLID-017"),
        ("SolidPyramid", "LAMYNUS-SOLID-018", "LAMYNUS-SOLID-018"),
        ("SolidCone", "LAMYNUS-SOLID-019", "LAMYNUS-SOLID-019"),
        ("SolidTruncatedCone", "LAMYNUS-SOLID-020", "LAMYNUS-SOLID-020"),
        ("SolidBoss", "LAMYNUS-SOLID-021", "LAMYNUS-SOLID-021"),
        ("SolidRib", "LAMYNUS-SOLID-022", ""),
        ("SolidSlab", "LAMYNUS-SOLID-024", ""),
        ("SolidSolidEditToolsHolesMakeHole", "LAMYNUS-SOLID-023", ""),
        ("SolidSolidEditToolsHolesArrayHole", "LAMYNUS-SOLID-025", ""),
        (
            "SolidSolidEditToolsHolesArrayHolePolar",
            "LAMYNUS-SOLID-026",
            "",
        ),
        ("SolidSolidEditToolsHolesMoveHole", "LAMYNUS-SOLID-027", ""),
        ("SolidSolidEditToolsFacesMoveFace", "LAMYNUS-SOLID-028", ""),
        ("SolidShell", "LAMYNUS-SOLID-029", "LAMYNUS-SOLID-029"),
        ("SolidPtOn", "LAMYNUS-TRANSFORM-019", ""),
        (
            "SolidBooleanSplit",
            "SolidBooleanSplit",
            "SolidBooleanSplit",
        ),
        ("SolidCreateSolid", "SolidCreateSolid", "SolidCreateSolid"),
        ("SolidGVDMultiPipe", "SolidGVDMultiPipe", "LAMYNUS-SOLID-011"),
        ("SolidBoxDiagonal", "SolidBoxDiagonal", "LAMYNUS-SOLID-012"),
        (
            "SolidBox3PointsHeight",
            "SolidBox3PointsHeight",
            "LAMYNUS-SOLID-012",
        ),
        (
            "SolidBoxVerticalBase",
            "SolidBoxVerticalBase",
            "LAMYNUS-SOLID-012",
        ),
        (
            "SolidBoxCenterofBaseCornerHeight",
            "SolidBoxCenterofBaseCornerHeight",
            "LAMYNUS-SOLID-012",
        ),
        ("SolidSphere2Points", "SolidSphere2Points", "LAMYNUS-SOLID-014"),
        ("SolidSphere3Points", "SolidSphere3Points", "LAMYNUS-SOLID-014"),
        ("SolidSphere4Points", "SolidSphere4Points", "LAMYNUS-SOLID-014"),
        (
            "SolidSphereAroundCurve",
            "SolidSphereAroundCurve",
            "LAMYNUS-SOLID-014",
        ),
        (
            "SolidSphereTangenttoCurves",
            "SolidSphereTangenttoCurves",
            "LAMYNUS-SOLID-014",
        ),
        (
            "SolidSphereFitSpheretoPoints",
            "SolidSphereFitSpheretoPoints",
            "LAMYNUS-SOLID-014",
        ),
    ];

    #[test]
    fn every_solid_icon_dispatches_its_documented_command() {
        use crate::session::{Controller, InvocationOrigin};
        use lamynus_core::{budget::Limits, model::Document};

        let menu: Vec<&str> = crate::menu_catalog::SOLID.to_vec();
        assert_eq!(
            menu,
            DOCUMENTED_ICONS.map(|(icon, _, _)| icon).to_vec(),
            "Solid palette order"
        );
        for (icon, command, resolved) in DOCUMENTED_ICONS {
            assert_eq!(
                crate::icons::feature_for(icon),
                Some(command),
                "{icon} must dispatch {command}"
            );
            if resolved.is_empty() {
                assert!(
                    Controller::availability(command).is_err(),
                    "{icon}: {command} has no owner and must stay disabled"
                );
                continue;
            }
            assert!(
                Controller::availability(command).is_ok(),
                "{icon}: {command}"
            );
            let mut controller =
                Controller::new(Document::new("solid icon binding"), Limits::default()).unwrap();
            controller
                .dispatch(command, InvocationOrigin::Menu)
                .unwrap_or_else(|error| panic!("{icon}: {command}: {error}"));
            assert_eq!(
                controller.active_feature(),
                Some(resolved),
                "{icon} ran the wrong command"
            );
            controller.cancel();
        }
        // The twenty-one documented L3 rows follow the authored palette order.
        let positions: Vec<usize> = BINDINGS
            .iter()
            .map(|binding| {
                menu.iter()
                    .position(|icon| *icon == binding.icon)
                    .unwrap_or_else(|| panic!("{} is not in the Solid palette", binding.icon))
            })
            .collect();
        assert!(
            positions.windows(2).all(|pair| pair[0] < pair[1]),
            "{positions:?}"
        );
    }
}
