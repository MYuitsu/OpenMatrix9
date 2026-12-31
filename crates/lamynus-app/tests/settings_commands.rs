// SPDX-License-Identifier: LGPL-2.1-or-later
//! Setting-parts commands (`LAMYNUS-L2-04-15`): the icon path stages a preview, the options change
//! it, Enter commits through the transaction (Undo restores), and every prong carries the
//! `lamynus.settings.prong` payload the editor and the settings mass read-out consume.
use lamynus_app::session::settings_commands::{
    BEAD_ON_CURVE, BEAD_ON_SURFACE, CHANNEL_BORDER, METAL_PIECE, PRONG_BUILDER, PRONG_EDITOR,
    PRONG_ON_SURFACE, PULL_TO_RAIL, ProngPayload, SETTINGS_MASS,
};
use lamynus_app::session::{Controller, InvocationOrigin};
use lamynus_core::gem::{gem_entity, GemSpec};
use lamynus_core::geometry::{Curve, Geometry, Transform};
use lamynus_core::identity::ObjectId;
use lamynus_core::model::Document;

const PRONG_SLOT: &str = "lamynus.settings.prong";

#[path="settings_pointer/handles.rs"]
mod pointer_handles;

fn place(entity: &mut lamynus_core::model::Entity, position: [f64; 3]) {
    entity.placement = Transform([
        [1.0, 0.0, 0.0, position[0]],
        [0.0, 1.0, 0.0, position[1]],
        [0.0, 0.0, 1.0, position[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]);
}

fn gem_document(positions: &[[f64; 3]]) -> (Document, Vec<ObjectId>) {
    let mut document = Document::new("settings");
    let mut ids = Vec::new();
    for (index, position) in positions.iter().enumerate() {
        let spec = GemSpec::round(2.0, 1.6).expect("gem spec");
        let mut entity = gem_entity(&format!("Gem {index}"), &spec, None).expect("gem entity");
        place(&mut entity, *position);
        ids.push(entity.id);
        document.entities.insert(entity.id, entity);
    }
    (document, ids)
}

fn gem_controller(positions: &[[f64; 3]]) -> Controller {
    let (document, ids) = gem_document(positions);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    controller.select_objects(&ids).expect("select gems");
    controller
}

fn insert(controller: &mut Controller, entity: lamynus_core::model::Entity) -> ObjectId {
    let id = entity.id;
    let mut document = controller.document().clone();
    document.entities.insert(entity.id, entity);
    *controller = Controller::new(document, Default::default()).expect("controller");
    id
}

fn labels(controller: &Controller, label: &str) -> Vec<ObjectId> {
    controller
        .document()
        .entities
        .values()
        .filter(|entity| entity.label == label)
        .map(|entity| entity.id)
        .collect()
}

fn line_curve(length: f64) -> Curve {
    Curve::Line {
        start: [0.0, 0.0, 0.0],
        end: [length, 0.0, 0.0],
        domain: [0.0, 1.0],
    }
}

#[test]
fn f6_bezel_presets_build_the_selected_section_and_restore_the_source() {
    use lamynus_app::session::head_commands::HeadDraft;
    use lamynus_core::settings::bezel::BezelMode;

    let mut previews = Vec::new();
    for (name, mode) in [
        ("Bezel", BezelMode::Bezel),
        ("UnderBezel", BezelMode::UnderBezel),
        ("GalleryRail", BezelMode::GalleryRail),
    ] {
        let mut controller = gem_controller(&[[0., 0., 0.]]);
        let source = controller.document().clone();
        let script = format!("_gvBezel _BezelType=_{name}");
        for from_f6 in [true, false] {
            if from_f6 {
                controller.dispatch(&script, InvocationOrigin::F6).unwrap();
            } else {
                controller.submit(&script).unwrap();
            }
            let HeadDraft::Bezel { params, bezel, .. } = &controller.head_pending().unwrap().draft
            else { panic!("expected bezel preview") };
            assert_eq!(params.mode, mode);
            assert!(bezel.volume_mm3 > 0.);
            let mesh = bezel.mesh.clone();
            if from_f6 {
                assert!(!previews.contains(&mesh));
                previews.push(mesh.clone());
            } else {
                assert_eq!(previews.last(), Some(&mesh));
            }
            assert_eq!(controller.document(), &source);
            controller.submit("Enter").unwrap();
            let bodies = controller.document().entities.values()
                .filter(|entity| entity.label == "Bezel").collect::<Vec<_>>();
            assert_eq!(bodies.len(), 1);
            assert_eq!(bodies[0].geometry, lamynus_core::geometry::Geometry::Mesh(mesh));
            controller.undo().unwrap();
            assert_eq!(controller.document(), &source);
            let ids = source.entities.keys().copied().collect::<Vec<_>>();
            controller.select_objects(&ids).unwrap();
        }
    }
}

#[test]
fn f6_drop_preset_builds_prongs_from_selected_gems_in_one_undo() {
    let mut controller=gem_controller(&[[0.,0.,0.],[2.5,0.,0.],[5.,0.,0.]]);
    let sources=controller.document().clone();
    controller.dispatch("_gvProngAdder _Drop=1.5",InvocationOrigin::F6).unwrap();
    let draft=&controller.settings_pending().unwrap().draft;
    let lamynus_app::session::settings_commands::SettingsDraft::Prongs{params,set,..}=draft else {panic!("prong builder")};
    assert_eq!(params.drop_mm,1.5);
    let count=set.count();
    assert!(count>0);
    assert_eq!(controller.document(),&sources);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(),sources.entities.len()+count);
    controller.undo().unwrap();
    assert_eq!(controller.document(),&sources);
}

#[test]
fn the_icon_stages_a_prong_set_and_enter_commits_one_body_per_prong() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    let before = controller.document().entities.len();
    let icon = controller.icon_target(PRONG_BUILDER, None).expect("prong icon");
    assert!(icon.enabled && !icon.addon);
    controller
        .dispatch(&icon.command, InvocationOrigin::Menu)
        .expect("icon starts the builder");
    let staged = controller.settings_pending().expect("staged command");
    assert!(staged.message.starts_with("Prong Builder:"), "{}", staged.message);
    let expected = match &staged.draft {
        lamynus_app::session::settings_commands::SettingsDraft::Prongs { set, .. } => set.count(),
        other => panic!("unexpected draft {other:?}"),
    };
    assert!(expected > 0);

    controller.submit("Enter").expect("commit");
    assert!(controller.settings_pending().is_none());
    let prongs = labels(&controller, "Prong");
    assert_eq!(prongs.len(), expected);
    assert_eq!(controller.document().entities.len(), before + expected);
    assert_eq!(controller.settings_features().len(), 1);
    for id in prongs {
        let entity = controller.document().entities.get(&id).expect("prong");
        let extension = entity.extension(PRONG_SLOT).expect("prong payload");
        let payload = ProngPayload::from_extension(extension).expect("payload parses");
        assert!(payload.feature_id.starts_with(PRONG_BUILDER));
        assert!(!payload.prong_id.is_empty());
    }
}

#[test]
fn an_option_changes_the_preview_before_the_commit() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("start");
    let first = match &controller.settings_pending().expect("pending").draft {
        lamynus_app::session::settings_commands::SettingsDraft::Prongs { set, .. } => set.count(),
        _ => panic!("wrong draft"),
    };
    controller
        .submit("Mode=4 Prongs 0 Degrees")
        .expect("mode option");
    let second = match &controller.settings_pending().expect("pending").draft {
        lamynus_app::session::settings_commands::SettingsDraft::Prongs { set, .. } => set.count(),
        _ => panic!("wrong draft"),
    };
    assert!(second > first, "{second} is not more than {first}");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Prong").len(), second);
}

#[test]
fn a_refused_option_keeps_the_command_and_its_last_preview() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("start");
    let error = controller.submit("Diameter=-2").expect_err("refused");
    assert!(matches!(error, lamynus_core::Error::Invalid(_)));
    assert!(controller.settings_pending().is_some());
    controller.submit("Enter").expect("commit");
    assert!(!labels(&controller, "Prong").is_empty());
}

#[test]
fn the_editor_edits_a_committed_prong_in_place() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Enter").expect("commit");
    let prong = labels(&controller, "Prong")[0];
    let prong_count = labels(&controller, "Prong").len();
    let before = controller.document().entities.get(&prong).expect("prong").clone();

    controller.select_objects(&[prong]).expect("select prong");
    controller
        .dispatch(PRONG_EDITOR, InvocationOrigin::Menu)
        .expect("editor starts");
    controller.submit("Diameter=1.6").expect("diameter option");
    controller.submit("Enter").expect("commit edit");

    let after = controller.document().entities.get(&prong).expect("prong").clone();
    assert_eq!(after.id, before.id);
    assert_ne!(after.geometry, before.geometry);
    let payload = ProngPayload::from_extension(
        after.extension(PRONG_SLOT).expect("payload"),
    )
    .expect("payload parses");
    assert!((payload.site.diameter_mm - 1.6).abs() < 1.0e-9);
    assert_eq!(labels(&controller, "Prong").len(), prong_count);
}

#[test]
fn the_editor_refuses_a_non_prong_selection() {
    let (document, _) = gem_document(&[[0.0, 0.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let id = labels(&controller, "Gem 0")[0];
    controller.select_objects(&[id]).expect("select gem");
    assert_eq!(
        controller
            .dispatch(PRONG_EDITOR, InvocationOrigin::Menu)
            .err(),
        Some(lamynus_core::Error::Invalid("prong editor needs prong bodies"))
    );
}

#[test]
fn metal_piece_top_mode_stages_a_cutter_and_commits_bodies() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Mode=Top").expect("top mode");
    let message = controller.settings_pending().expect("pending").message.clone();
    assert!(message.contains("cutter"), "{message}");
    controller.submit("Enter").expect("commit");
    assert!(!labels(&controller, "Metal Piece").is_empty());
    // A cutter is committed as a body but never counted as weighed metal.
    assert_eq!(controller.settings_features().len(), 0);
    assert_eq!(controller.settings_cutter_count(), 1);
}

#[test]
fn the_channel_border_commits_two_guide_curves() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    controller
        .dispatch(CHANNEL_BORDER, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Offset=0.3").expect("offset option");
    controller.submit("Enter").expect("commit");
    let left = labels(&controller, "Channel Border Left");
    let right = labels(&controller, "Channel Border Right");
    assert_eq!(left.len(), 1);
    assert_eq!(right.len(), 1);
    for id in [left[0], right[0]] {
        assert!(matches!(
            controller.document().entities.get(&id).expect("border").geometry,
            Geometry::Curve(_)
        ));
    }
}

#[test]
fn bead_on_curve_commits_the_run_along_the_selected_curve() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let guide = insert(
        &mut controller,
        lamynus_core::model::Entity::new("Guide", Geometry::Curve(line_curve(10.0)), None),
    );
    controller.select_objects(&[guide]).expect("select guide");
    controller
        .dispatch(BEAD_ON_CURVE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Spacing=1").expect("spacing option");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Bead").len(), 11);
    assert_eq!(controller.settings_features().len(), 1);
}

#[test]
fn bead_count_drives_the_run_and_spacing_returns_to_auto() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let guide = insert(
        &mut controller,
        lamynus_core::model::Entity::new("Guide", Geometry::Curve(line_curve(10.0)), None),
    );
    controller.select_objects(&[guide]).expect("select guide");
    controller
        .dispatch(BEAD_ON_CURVE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Count=5").expect("count option");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Bead").len(), 5);
    // The next run is driven by spacing again; the count does not leak between commands.
    controller.select_objects(&[guide]).expect("select guide");
    controller
        .dispatch(BEAD_ON_CURVE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Spacing=2.5").expect("spacing option");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Bead").len(), 10);
}

#[test]
fn a_refused_bead_count_keeps_the_staged_command() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let guide = insert(
        &mut controller,
        lamynus_core::model::Entity::new("Guide", Geometry::Curve(line_curve(10.0)), None),
    );
    controller.select_objects(&[guide]).expect("select guide");
    controller
        .dispatch(BEAD_ON_CURVE, InvocationOrigin::Menu)
        .expect("start");
    assert_eq!(
        controller.submit("Count=1").err(),
        Some(lamynus_core::Error::Invalid("bead count"))
    );
    assert!(controller.settings_pending().is_some());
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn cutter_features_stay_out_of_the_mass() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Mode=Top").expect("top mode");
    controller.submit("Enter").expect("commit cutter");
    // A cutter alone leaves nothing to weigh.
    assert_eq!(
        controller.submit(SETTINGS_MASS).err(),
        Some(lamynus_core::Error::Missing("settings mass features"))
    );
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Mode=Outside").expect("outside mode");
    controller.submit("Enter").expect("commit metal");
    controller.submit(SETTINGS_MASS).expect("mass command");
    let report = controller.settings_mass_report().expect("mass report");
    assert_eq!(report.features, 1);
    assert_eq!(report.excluded_cutters, 1);
    assert!(report.text.contains("1 cutter excluded"), "{}", report.text);
}

#[test]
fn metal_piece_can_follow_a_committed_channel_border() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    controller
        .dispatch(CHANNEL_BORDER, InvocationOrigin::Menu)
        .expect("border start");
    controller.submit("Enter").expect("border commit");
    assert!(!labels(&controller, "Channel Border Left").is_empty());
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("metal start");
    controller.submit("Border=On").expect("border option");
    controller.submit("Enter").expect("metal commit");
    assert_eq!(labels(&controller, "Metal Piece").len(), 2);
    let features = controller.settings_features();
    assert_eq!(features.len(), 1);
    assert!(features[0].1 > 0.0);
}

#[test]
fn metal_piece_curve_mode_uses_the_committed_border() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    controller
        .dispatch(CHANNEL_BORDER, InvocationOrigin::Menu)
        .expect("border start");
    controller.submit("Enter").expect("border commit");
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("metal start");
    controller.submit("Border=On").expect("border option");
    controller.submit("Mode=Curve").expect("curve mode");
    let message = controller.settings_pending().expect("pending").message.clone();
    assert!(message.contains("Curve"), "{message}");
    controller.submit("Enter").expect("curve commit");
    assert_eq!(labels(&controller, "Metal Piece").len(), 2);
}

#[test]
fn metal_piece_curve_mode_without_a_border_is_refused() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("start");
    assert_eq!(
        controller.submit("Mode=Curve").err(),
        Some(lamynus_core::Error::Missing("metal piece curve"))
    );
    assert!(controller.settings_pending().is_some());
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn metal_piece_curve_mode_uses_the_picked_curve() {
    // The sheet's Curve mode prompts for "a curve on the target surface"; the picked curve is
    // part of the same selection as the gems and orients the metal walls.
    let (mut document, gems) = gem_document(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    let guide = lamynus_core::model::Entity::new("Guide", Geometry::Curve(line_curve(6.0)), None);
    let guide_id = guide.id;
    document.entities.insert(guide_id, guide);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let mut selection = gems;
    selection.push(guide_id);
    controller
        .select_objects(&selection)
        .expect("select row and curve");
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("metal start");
    controller.submit("Mode=Curve").expect("curve mode");
    let message = controller.settings_pending().expect("pending").message.clone();
    assert!(message.contains("picked curve"), "{message}");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Metal Piece").len(), 2);
}

#[test]
fn metal_piece_border_without_a_border_is_refused() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(METAL_PIECE, InvocationOrigin::Menu)
        .expect("start");
    assert_eq!(
        controller.submit("Border=On").err(),
        Some(lamynus_core::Error::Missing("metal piece channel border"))
    );
    assert!(controller.settings_pending().is_some());
    controller.submit("Cancel").expect("cancel");
}

fn plane_entity(controller: &mut Controller) -> ObjectId {
    let limits = Default::default();
    let plane = lamynus_core::surface_kernel::plane(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
        &limits,
    )
    .expect("plane");
    insert(
        controller,
        lamynus_core::model::Entity::new("Plane", Geometry::Surface(plane), None),
    )
}

#[test]
fn prong_on_surface_stages_from_a_surface_and_commits_one_prong() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let surface = plane_entity(&mut controller);
    controller.select_objects(&[surface]).expect("select plane");
    controller
        .dispatch(PRONG_ON_SURFACE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Diameter=1.2").expect("diameter option");
    controller.submit("UV=0.4,0.6").expect("uv option");
    controller.submit("Enter").expect("commit");
    let prongs = labels(&controller, "Prong");
    assert_eq!(prongs.len(), 1);
    let payload = ProngPayload::from_extension(
        controller.document().entities.get(&prongs[0]).expect("prong").extension(PRONG_SLOT).expect("payload"),
    )
    .expect("payload parses");
    // The plane is z=0, so the surface prong sits on it.
    assert!(payload.site.frame.origin[2].abs() < 1.0e-9);
    assert_eq!(controller.settings_features().len(), 1);
}

#[test]
fn the_prong_builder_stages_the_documented_option_row() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("start");
    let tokens: Vec<&str> = controller
        .settings_option_tokens()
        .into_iter()
        .map(|(token, _)| token)
        .collect();
    for expected in ["Mode=", "Diameter=", "Height=", "Nudge=", "Ends=", "Spacing=", "Enter", "Cancel"] {
        assert!(tokens.contains(&expected), "{expected} missing from {tokens:?}");
    }
    controller.submit("Cancel").expect("cancel");
    assert!(controller.settings_pending().is_none());
    assert!(labels(&controller, "Prong").is_empty());
}

#[test]
fn bead_on_surface_places_one_bead_on_the_picked_uv() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let limits = Default::default();
    let plane = lamynus_core::surface_kernel::plane(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
        &limits,
    )
    .expect("plane");
    let surface = insert(
        &mut controller,
        lamynus_core::model::Entity::new("Plane", Geometry::Surface(plane), None),
    );
    controller.select_objects(&[surface]).expect("select plane");
    controller
        .dispatch(BEAD_ON_SURFACE, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Scale=2").expect("scale option");
    controller.submit("Enter").expect("commit");
    assert_eq!(labels(&controller, "Bead").len(), 1);
}

#[test]
fn pull_to_rail_needs_a_selected_circle_rail() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let id = labels(&controller, "Gem 0")[0];
    controller.select_objects(&[id]).expect("select");
    assert_eq!(
        controller.dispatch(PULL_TO_RAIL, InvocationOrigin::Menu).err(),
        Some(lamynus_core::Error::Missing("pull needs a selected circle rail"))
    );
}

#[test]
fn pull_to_rail_moves_a_selected_mesh_onto_the_rail() {
    let (document, _) = gem_document(&[[10.0, 10.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let rail = insert(
        &mut controller,
        lamynus_core::model::Entity::new(
            "Rail",
            Geometry::Curve(Curve::Circle {
                center: [0.0, 0.0, 0.0],
                x: [1.0, 0.0, 0.0],
                y: [0.0, 1.0, 0.0],
                radius: 10.0,
                domain: [0.0, 1.0],
                angle_domain: None,
            }),
            None,
        ),
    );
    let mesh = lamynus_core::settings::sphere([14.0, 0.0, 0.0], 2.0, 16).expect("sphere");
    let mut object = lamynus_core::model::Entity::new("Ball", Geometry::Mesh(mesh), None);
    place(&mut object, [14.0, 0.0, 0.0]);
    let ball = insert(&mut controller, object);
    controller.select_objects(&[rail, ball]).expect("select both");

    controller
        .dispatch(PULL_TO_RAIL, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Enter").expect("commit");

    let placement = controller.document().entities.get(&ball).expect("ball").placement.0;
    let x = placement[0][3];
    let y = placement[1][3];
    let radial = (x * x + y * y).sqrt();
    assert!((radial - 10.0).abs() < 1.0e-6, "radial {radial}");
    let _ = SETTINGS_MASS;
}

#[test]
fn settings_mass_reports_grams_from_the_committed_features() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]]);
    assert_eq!(
        controller.submit(SETTINGS_MASS).err(),
        Some(lamynus_core::Error::Missing("settings mass features"))
    );
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("start");
    controller.submit("Enter").expect("commit");
    controller.submit(SETTINGS_MASS).expect("mass command");
    let report = controller.settings_mass_report().expect("mass report");
    assert!(report.grams > 0.0, "{}", report.text);
    assert!(report.dwt > 0.0);
    assert_eq!(report.features, 1);
    assert!(report.text.starts_with("Settings Mass:"), "{}", report.text);
}

#[test]
fn every_icon_alias_resolves_to_its_own_feature() {
    for (alias, feature) in [
        ("ProngBuilder", PRONG_BUILDER),
        ("Prong Editor", PRONG_EDITOR),
        ("MetalPiece", METAL_PIECE),
        ("ChannelBorder", CHANNEL_BORDER),
        ("BeadOnCrv", BEAD_ON_CURVE),
        ("BeadOnSurface", BEAD_ON_SURFACE),
        ("PullToRail", PULL_TO_RAIL),
    ] {
        assert_eq!(Controller::resolve_alias(alias), Some(feature), "{alias}");
    }
}

#[test]
fn a_command_without_a_gem_selection_is_refused() {
    let (document, _) = gem_document(&[[0.0, 0.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    // Prong Builder opens in viewport-pick mode when nothing is selected, and refuses Enter
    // until at least 2 gems are picked.
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("opens in pick mode");
    assert!(controller.prong_needs_pick());
    assert_eq!(
        controller.submit("Enter").err(),
        Some(lamynus_core::Error::Missing("gem row selection"))
    );
    controller.submit("Cancel").expect("cancel");

    assert_eq!(
        controller.dispatch(METAL_PIECE, InvocationOrigin::Menu).err(),
        Some(lamynus_core::Error::Missing("gem row selection"))
    );
}

#[test]
fn prong_default_follows_picks_until_the_user_sets_a_mode() {
    use lamynus_app::session::settings_commands::SettingsDraft;
    use lamynus_core::settings::prong::ProngMode;

    let (document, ids) = gem_document(&[[0.; 3], [2.5, 0., 0.]]);
    let mut c = Controller::new(document, Default::default()).unwrap();
    let layout = |c: &Controller| {
        let SettingsDraft::Prongs { params, set, .. } = &c.settings_pending().unwrap().draft
        else { panic!("expected prong preview") };
        (params.mode, set.count())
    };
    c.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    c.prong_pick_object(ids[0]).unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_NORTH_DEFAULT, 4));
    c.prong_pick_object(ids[0]).unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_NORTH_DEFAULT, 4));
    c.prong_pick_object(ids[1]).unwrap();
    assert_eq!(layout(&c).0, ProngMode::GEM_FLOW_DEFAULT);
    c.submit("Cancel").unwrap();

    c.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    c.prong_pick_object(ids[0]).unwrap();
    c.submit("Family=North").unwrap();
    c.prong_pick_object(ids[1]).unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_NORTH_DEFAULT, 8));
    c.prong_reset().unwrap();
    assert_eq!(layout(&c).0, ProngMode::GEM_FLOW_DEFAULT);
    c.submit("Cancel").unwrap();

    c.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    c.submit("Family=Flow").unwrap();
    c.prong_pick_object(ids[0]).unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_FLOW_DEFAULT, 0));
    c.submit("Reset").unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_NORTH_DEFAULT, 4));
    c.submit("Cancel").unwrap();

    c.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    c.submit("Family=Flow").unwrap();
    c.select_objects(&[ids[0]]).unwrap();
    c.prong_load_selected().unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_FLOW_DEFAULT, 0));
    c.prong_pick_object(ids[1]).unwrap();
    let (mode, count) = layout(&c);
    assert_eq!(mode, ProngMode::GEM_FLOW_DEFAULT);
    assert!(count > 0);
    c.submit("Cancel").unwrap();
    c.clear_selection();

    c.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    c.select_objects(&[ids[0]]).unwrap();
    c.prong_load_selected().unwrap();
    c.prong_reset().unwrap();
    assert_eq!(layout(&c), (ProngMode::GEM_NORTH_DEFAULT, 4));
    c.submit("").unwrap();
    assert_eq!(c.document().entities.len(), 6);
    c.undo().unwrap();
    assert_eq!(c.document().entities.len(), 2);
}

#[test]
fn prong_builder_empty_pick_modes_dimensions_styles_and_undo_redo() {
    let (document, gem_ids) = gem_document(&[
        [0.0, 0.0, 0.0],
        [2.5, 0.0, 0.0],
        [5.0, 0.0, 0.0],
    ]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");

    // Empty selection opens Prong Builder in pick mode.
    controller
        .dispatch(PRONG_BUILDER, InvocationOrigin::Menu)
        .expect("open empty");
    assert!(controller.prong_needs_pick());
    controller.prong_pick_object(gem_ids[0]).unwrap();
    assert!(controller.prong_needs_pick());
    controller.prong_pick_object(gem_ids[1]).unwrap();
    controller.prong_pick_object(gem_ids[2]).unwrap();

    // Test new Gem Flow modes + "1 Left 2 Right" alias + Gem North "6 Prongs 90 Degrees".
    for (mode_name, expected_count) in [
        ("2 Prongs 90", 6),
        ("2 Prongs 45", 6),
        ("4 Prongs", 12),
        ("1 Left 2 Right", 12),
    ] {
        controller.submit(&format!("Mode={mode_name}")).unwrap();
        let lamynus_app::session::settings_commands::SettingsDraft::Prongs { set, .. } =
            &controller.settings_pending().unwrap().draft
        else {
            panic!("expected prong builder");
        };
        assert_eq!(set.count(), expected_count, "mode {mode_name}");
    }

    controller.submit("Mode=6 Prongs 90 Degrees").unwrap();
    controller.submit("Diameter=0.7").unwrap();
    controller.submit("SmallDiameter=0.5").unwrap();
    controller.submit("Height=1.2").unwrap();
    controller.submit("SmallHeight=0.9").unwrap();
    controller.submit("Drop=0.4").unwrap();
    controller.submit("Nudge=15%").unwrap();
    controller.submit("Fillet=60%").unwrap();
    controller.submit("Taper=10%").unwrap();
    controller.submit("Rotate=5").unwrap();
    controller.submit("Ends=Follow Mode").unwrap();
    controller.submit("Spacing=Auto").unwrap();

    // Save custom style, Reset, then re-apply custom style.
    controller.prong_save_style("MyTestStyle").unwrap();
    controller.submit("Reset").unwrap();
    let lamynus_app::session::settings_commands::SettingsDraft::Prongs { params, .. } =
        &controller.settings_pending().unwrap().draft
    else {
        panic!("expected prong builder");
    };
    assert!((params.large_diameter_mm - 1.0).abs() < 1e-9);
    controller.submit("Style=MyTestStyle").unwrap();
    let lamynus_app::session::settings_commands::SettingsDraft::Prongs { params, .. } =
        &controller.settings_pending().unwrap().draft
    else {
        panic!("expected prong builder");
    };
    assert!((params.large_diameter_mm - 0.7).abs() < 1e-9);
    assert!((params.fillet - 0.6).abs() < 1e-9);

    controller.submit("Enter").unwrap();
    let committed = labels(&controller, "Prong").len();
    assert!(committed > 0);
    controller.undo().unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 0);
    controller.redo().unwrap();
    assert_eq!(labels(&controller, "Prong").len(), committed);
}

#[test]
fn prong_editor_empty_pick_all_dimensions_add_prong_set_gem_and_undo() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    let gem_ids: Vec<ObjectId> = controller.selected_ordered();
    controller.dispatch(PRONG_BUILDER, InvocationOrigin::Menu).unwrap();
    controller.submit("Mode=4 Prongs 0 Degrees").unwrap();
    controller.submit("Enter").unwrap();
    let prong_ids = labels(&controller, "Prong");
    let initial_count = prong_ids.len();
    assert!(initial_count >= 12);

    // Open Prong Editor with empty selection -> pick mode.
    controller.clear_selection();
    controller.dispatch(PRONG_EDITOR, InvocationOrigin::Menu).unwrap();
    assert!(controller.prong_needs_pick());
    controller.prong_pick_object(prong_ids[0]).unwrap();
    assert!(!controller.prong_needs_pick());

    // Edit parameters including Nudge (must shift origin even without Angle) + Fillet/Taper/Drop/Rotate.
    let before_payload = ProngPayload::from_extension(
        controller.document().entities[&prong_ids[0]].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    controller.submit("Diameter=1.4").unwrap();
    controller.submit("Height=1.8").unwrap();
    controller.submit("Drop=0.7").unwrap();
    controller.submit("Nudge=30%").unwrap();
    controller.submit("Fillet=80%").unwrap();
    controller.submit("Taper=15%").unwrap();
    controller.submit("Rotate=10").unwrap();
    controller.submit("Angle=45").unwrap();

    // Add a duplicate prong inside the same editor session.
    controller.prong_editor_add_prong().unwrap();
    controller.submit("Enter").unwrap();

    assert_eq!(labels(&controller, "Prong").len(), initial_count + 1);
    let after_payload = ProngPayload::from_extension(
        controller.document().entities[&prong_ids[0]].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    assert_ne!(after_payload.site.frame.origin, before_payload.site.frame.origin);
    assert!((after_payload.params.drop_mm - 0.7).abs() < 1e-9);
    assert!((after_payload.params.fillet - 0.8).abs() < 1e-9);
    assert!((after_payload.params.taper - 0.15).abs() < 1e-9);
    assert!((after_payload.params.rotate_deg - 10.0).abs() < 1e-9);
    assert!((after_payload.params.nudge - 0.30).abs() < 1e-9);

    // Re-open editor on the same prong and test Set Gem onto gem_ids[2].
    controller.select_objects(&[prong_ids[0]]).unwrap();
    controller.dispatch(PRONG_EDITOR, InvocationOrigin::Menu).unwrap();
    if let Some(pending) = controller.settings_pending_mut()
        && let lamynus_app::session::settings_commands::SettingsDraft::Editor { pick_gem, .. } = &mut pending.draft
    {
        *pick_gem = true;
    }
    controller.prong_pick_object(gem_ids[2]).unwrap();
    controller.submit("Enter").unwrap();
    let reanchored = ProngPayload::from_extension(
        controller.document().entities[&prong_ids[0]].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    assert!((reanchored.site.anchor_center[0] - 5.0).abs() < 1e-6);

    controller.undo().unwrap();
    let undone = ProngPayload::from_extension(
        controller.document().entities[&prong_ids[0]].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    assert_eq!(undone.site.anchor_center, after_payload.site.anchor_center);
}

#[test]
fn prong_on_surface_pick_shortcuts_multi_place_undo_and_f6_preset() {
    use lamynus_app::session::context_presets::ContextPreset;
    use lamynus_scene::camera::Ray;

    let (document, _) = gem_document(&[[20.0, 20.0, 0.0]]);
    let mut controller = Controller::new(document, Default::default()).expect("controller");
    let surface_id = plane_entity(&mut controller);

    // 1. Open with empty selection -> pick surface -> shortcuts -> multi-place -> Undo Last -> commit.
    controller.clear_selection();
    controller.dispatch(PRONG_ON_SURFACE, InvocationOrigin::Menu).unwrap();
    assert!(controller.prong_needs_pick());
    controller.prong_pick_object(surface_id).unwrap();
    assert!(controller.prong_surface_ready());

    for key in ["E", "Q", "W", "S", "D", "A", "X", "Z", "F", "V", "Keys", "Flip"] {
        controller.submit(key).unwrap();
    }
    controller.submit("Reset").unwrap();

    let ray1 = Ray { origin: [2.0, 2.0, 10.0], direction: [0.0, 0.0, -1.0] };
    let ray2 = Ray { origin: [7.0, 6.0, 10.0], direction: [0.0, 0.0, -1.0] };
    controller.prong_surface_hover(ray1);
    controller.prong_surface_click(ray1).unwrap();
    controller.prong_surface_click(ray2).unwrap();
    assert!(controller.prong_surface_undo_last());
    controller.prong_surface_click(ray2).unwrap();
    controller.submit("Enter").unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 2);

    controller.undo().unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 0);
    controller.redo().unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 2);

    // 2. Test F6 macro from f6_actions.json line 189.
    let f6_script = "_gvProngonSurface _diameter=.55 _drop=.25 _height=.55 _taper=0  _fillet=70";
    let preset = ContextPreset::parse(f6_script).expect("F6 ProngOnSurface preset parses");
    controller.select_objects(&[surface_id]).unwrap();
    preset.start(&mut controller, f6_script, InvocationOrigin::F6).unwrap();
    let lamynus_app::session::settings_commands::SettingsDraft::ProngSurface { params, .. } =
        &controller.settings_pending().unwrap().draft
    else {
        panic!("expected ProngSurface draft");
    };
    assert!((params.diameter_mm - 0.55).abs() < 1e-9);
    assert!((params.drop_mm - 0.25).abs() < 1e-9);
    assert!((params.height_mm - 0.55).abs() < 1e-9);
    assert!((params.fillet - 0.70).abs() < 1e-9);
    controller.submit("Enter").unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 3);
}

#[test]
fn surface_prongs_follow_viewport_hover_and_two_left_clicks() {
    use eframe::egui::{self, Event};
    use lamynus_app::{session::settings_commands::SettingsDraft, ui::MatrixApp};
    use lamynus_scene::{camera::{Camera, Viewport}, workspace::ViewId};

    let mut app = MatrixApp::new(Document::with_template_tolerance("Surface pointer audit")).unwrap();
    let target = plane_entity(&mut app.controller);
    app.controller.clear_selection();
    app.controller.submit("gvProngOnSurface").unwrap();
    let id = ViewId::LookingDown;
    app.controller.workspace.toggle_maximize(id).unwrap();
    let camera = Camera::orthographic([5.,5.,100.],[5.,5.,0.],[0.,1.,0.],16.).unwrap();
    app.controller.workspace.views.get_mut(&id).unwrap().camera = camera.clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| {
        let input = egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO, egui::vec2(1600.,1000.))), ..Default::default() };
        let mut frame = ctx.run_ui(input, |ui| app.show(ui));
        frame.textures_delta.clear();
    };
    for _ in 0..3 { frame(&mut app, vec![]); }
    let rect = app.view_rects[&id];
    let vp = Viewport { origin: [rect.left() as f64,rect.top() as f64],
        size: [rect.width() as f64,rect.height() as f64] };
    let at = |point| {
        let p=camera.project(point,vp).unwrap().unwrap().screen;
        egui::pos2(p[0] as f32,p[1] as f32)
    };
    let click = |app: &mut MatrixApp, pos| {
        frame(app, vec![Event::PointerMoved(pos)]);
        for pressed in [true,false] {
            frame(app,vec![Event::PointerButton { pos,button:egui::PointerButton::Primary,
                pressed,modifiers:egui::Modifiers::NONE }]);
        }
    };
    click(&mut app,at([6.,4.,0.]));
    assert!(app.controller.prong_surface_ready(),"first click must select the surface");
    let points = [[6.,3.,0.],[8.,4.,0.]];
    for (i,&point) in points.iter().enumerate() {
        frame(&mut app,vec![Event::PointerMoved(at(point))]);
        let SettingsDraft::ProngSurface { surface_id, preview, placed, .. } =
            &app.controller.settings_pending().unwrap().draft else {panic!("surface tool")};
        assert_eq!(*surface_id,Some(target));
        assert_eq!(placed.len(),i);
        let hit = preview.as_ref().expect("hover preview").0.frame.origin;
        assert!((hit[0]-point[0]).abs()<0.02 && (hit[1]-point[1]).abs()<0.02,"hover {hit:?} vs {point:?}");
        click(&mut app,at(point));
        let SettingsDraft::ProngSurface { placed, .. } =
            &app.controller.settings_pending().unwrap().draft else { panic!("surface tool") };
        assert_eq!(placed.len(), i + 1);
        let center = placed[i].0.frame.origin;
        assert!((center[0]-point[0]).abs()<0.02 && (center[1]-point[1]).abs()<0.02,
            "placed at {center:?}, expected {point:?}");
    }
    click(&mut app, at([11., 4., 0.]));
    let SettingsDraft::ProngSurface { preview, placed, .. } =
        &app.controller.settings_pending().unwrap().draft else { panic!("surface tool") };
    assert_eq!(placed.len(), 2, "click one mm outside must not queue a prong");
    assert!(preview.is_none(), "clear hover when the pointer leaves the face");
    assert!(labels(&app.controller,"Prong").is_empty());
    app.controller.submit("Enter").unwrap();
    assert_eq!(labels(&app.controller,"Prong").len(),2);
    app.controller.undo().unwrap();
    assert!(labels(&app.controller,"Prong").is_empty());
}

#[test]
fn prong_ui_panels_register_and_render_full_matrix_app_frames() {
    use eframe::egui::{self, Pos2, Rect, Vec2};
    use lamynus_app::{
        session::settings_commands::ProngTool,
        tool_panel::ToolPanel,
        ui::MatrixApp,
    };

    for tool in [ProngTool::Builder, ProngTool::Editor, ProngTool::OnSurface] {
        let panel = ToolPanel::Prong(tool);
        assert!(ToolPanel::ALL.contains(&panel));
        assert_eq!(ToolPanel::from_key(panel.key()), Some(panel));
    }

    let (mut doc, gem_ids) = gem_document(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0], [5.0, 0.0, 0.0]]);
    let plane = lamynus_core::surface_kernel::plane(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
        &Default::default(),
    )
    .unwrap();
    let srf = lamynus_core::model::Entity::new("Plane", Geometry::Surface(plane), None);
    let srf_id = srf.id;
    doc.entities.insert(srf_id, srf);

    let mut app = MatrixApp::new(doc).expect("app");
    let ctx = egui::Context::default();
    let run_frame = |app: &mut MatrixApp| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        out.textures_delta.clear();
    };

    // 1. Prong Builder (Gem Flow + Gem North)
    app.controller.select_objects(&gem_ids).unwrap();
    app.controller.submit("gvProngAdder").unwrap();
    run_frame(&mut app);
    app.controller.submit("Mode=4 Prongs 0 Degrees").unwrap();
    run_frame(&mut app);
    app.controller.submit("Enter").unwrap();
    let prong_id = *app
        .controller
        .document()
        .entities
        .iter()
        .find_map(|(id, e)| (e.label == "Prong").then_some(id))
        .unwrap();

    // 2. Prong Editor
    app.controller.select_objects(&[prong_id]).unwrap();
    app.controller.submit("gvProngEditor").unwrap();
    run_frame(&mut app);
    app.controller.prong_cancel();

    // 3. Prong on Surface
    app.controller.select_objects(&[srf_id]).unwrap();
    app.controller.submit("gvProngOnSurface").unwrap();
    run_frame(&mut app);
    app.controller.prong_cancel();
}

#[test]
fn phase1_prong_editor_independent_multi_prong_and_added_editing() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
    let g0 = labels(&controller, "Gem 0")[0];
    let g1 = labels(&controller, "Gem 1")[0];
    controller.select_objects(&[g0, g1]).unwrap();
    controller.submit("gvProngAdder").unwrap();
    controller.submit("Enter").unwrap();

    let prongs = labels(&controller, "Prong");
    assert!(prongs.len() >= 2);
    let p0 = prongs[0];
    let p1 = prongs[1];
    let p1_before = ProngPayload::from_extension(
        controller.document().entities[&p1].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();

    // Edit only prong 0 (active_index = 0), then AddProng and edit the added prong too.
    controller.select_objects(&[p0, p1]).unwrap();
    controller.submit("gvProngEditor").unwrap();
    controller.submit("Diameter=1.75").unwrap();
    controller.submit("AddProng").unwrap();
    controller.submit("Height=1.90").unwrap();
    controller.submit("Enter").unwrap();

    let p0_after = ProngPayload::from_extension(
        controller.document().entities[&p0].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    let p1_after = ProngPayload::from_extension(
        controller.document().entities[&p1].extension(PRONG_SLOT).unwrap(),
    )
    .unwrap();
    assert!((p0_after.site.diameter_mm - 1.75).abs() < 1.0e-9);
    assert_eq!(p1_after.site.diameter_mm, p1_before.site.diameter_mm);
    assert_eq!(labels(&controller, "Prong").len(), prongs.len() + 1);
}

#[test]
fn phase1_surface_tools_accept_mesh_targets_and_aliases() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0]]);
    let box_mesh = lamynus_core::settings::sphere([0.0, 0.0, 0.0], 4.0, 16).unwrap();
    let mesh_id = insert(
        &mut controller,
        lamynus_core::model::Entity::new("TargetMesh", Geometry::Mesh(box_mesh), None),
    );
    controller.select_objects(&[mesh_id]).unwrap();
    controller.submit("gvProngOnSurface").unwrap();
    controller.submit("Rotate=35").unwrap();
    controller.submit("Enter").unwrap();
    assert_eq!(labels(&controller, "Prong").len(), 1);

    controller.select_objects(&[mesh_id]).unwrap();
    controller.submit("gvBeadOnSurface").unwrap();
    controller.submit("Flip=On").unwrap();
    controller.submit("Enter").unwrap();
    assert_eq!(labels(&controller, "Bead").len(), 1);
}

#[test]
fn phase1_metal_bead_border_and_pull_to_rail_phase1_options() {
    let mut controller = gem_controller(&[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 3.0, 0.0]]);
    let g0 = labels(&controller, "Gem 0")[0];
    let g1 = labels(&controller, "Gem 1")[0];
    let g2 = labels(&controller, "Gem 2")[0];

    // Metal Piece ClosedOutside auto-switches row to Closed and accepts EndOffset/TweakCorners.
    controller.select_objects(&[g0, g1, g2]).unwrap();
    controller.submit("gvMetalPiece").unwrap();
    controller.submit("Mode=ClosedOutside").unwrap();
    controller.submit("EndOffset=0.3").unwrap();
    controller.submit("TweakCorners=On").unwrap();
    controller.submit("Enter").unwrap();
    assert!(!labels(&controller, "Metal Piece").is_empty());

    // Channel Border with gvChannelBorderCurve alias, Spacing=, TweakCorners=, Closed=.
    controller.select_objects(&[g0, g1, g2]).unwrap();
    controller.submit("gvChannelBorderCurve").unwrap();
    controller.submit("Spacing=0.6").unwrap();
    controller.submit("TweakCorners=On").unwrap();
    controller.submit("Closed=On").unwrap();
    controller.submit("Enter").unwrap();
    assert_eq!(labels(&controller, "Channel Border Left").len(), 1);

    // Bead on Curve with EndSize=, Gap=, Flip=On, GemTops=On.
    let curve_id = insert(
        &mut controller,
        lamynus_core::model::Entity::new("GuideCrv", Geometry::Curve(line_curve(10.0)), None),
    );
    controller.select_objects(&[curve_id]).unwrap();
    controller.submit("gvBeadOnCrv").unwrap();
    controller.submit("Size=1.0").unwrap();
    controller.submit("EndSize=1.8").unwrap();
    controller.submit("Gap=0.2").unwrap();
    controller.submit("Flip=On").unwrap();
    controller.submit("GemTops=On").unwrap();
    controller.submit("Enter").unwrap();
    assert!(!labels(&controller, "Bead").is_empty());

    // Pull to Rail auto-resolves "Ring Rail" and supports Mode=Conform Zone=/Gap=.
    insert(
        &mut controller,
        lamynus_core::model::Entity::new(
            "Ring Rail",
            Geometry::Curve(Curve::Circle {
                center: [0.0, 0.0, 0.0],
                x: [1.0, 0.0, 0.0],
                y: [0.0, 1.0, 0.0],
                radius: 10.0,
                domain: [0.0, 1.0],
                angle_domain: None,
            }),
            None,
        ),
    );
    let head_mesh = lamynus_core::settings::sphere([0.0, 0.0, 0.0], 4.0, 16).unwrap();
    let mut part = lamynus_core::model::Entity::new("HeadPart", Geometry::Mesh(head_mesh), None);
    place(&mut part, [14.0, 0.0, 0.0]);
    let part_id = insert(&mut controller, part);
    controller.select_objects(&[part_id]).unwrap();
    controller.submit("gvPullToRail").unwrap();
    controller.submit("Mode=Conform").unwrap();
    controller.submit("Zone=35").unwrap();
    controller.submit("Gap=0.1").unwrap();
    controller.submit("Enter").unwrap();
}
