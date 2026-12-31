// SPDX-License-Identifier: LGPL-2.1-or-later
//! Application contract tests for the gem tools (`LAMYNUS-L2-04-09`, L3-003..007).
//!
//! Every test drives the same command surface the icons and the command line use. The owner
//! schema/mesh tests live in `crates/lamynus-core/tests/gem_assets.rs`; this file proves the
//! session wiring: preview, Apply transaction, Undo/Redo, replacement identity, layer routing,
//! locked-layer policy, custom profile validation, builders, positioner sharing and the F6
//! Gem Properties adapter.

use std::collections::BTreeSet;

use lamynus_app::f6::{self, Providers};
use lamynus_app::session::{
    Controller, InvocationOrigin,
    gem::{BAGUETTE, CUSTOM, EMERALD, LOADER, POSITIONER, PROPERTIES},
};
use lamynus_core::{
    budget::Limits,
    gem::{GemCut, GemShape, build_mesh, gem_record, gem_record_in, instance_count},
    geometry::{Curve, Geometry},
    identity::ObjectId,
    layers::PresetSlot,
    model::{Document, Entity, Layer},
};

/// A committed gem is one editable body: an OCCT B-Rep when the kernel feature is enabled, the
/// portable mesh otherwise. Both are the same authored boundary.
fn is_gem_body(geometry: &Geometry) -> bool {
    matches!(geometry, Geometry::Mesh(_) | Geometry::Brep(_))
}

fn controller() -> Controller {
    Controller::new(Document::new("gems"), Limits::default()).expect("controller")
}

#[test]
fn pearl_shading_shares_dome_normals_without_moving_triangle_corners() {
    let mut app = controller();
    for token in ["GemLoader", "Cut=Pearl", "BRep=No", ""] {
        app.submit(token).unwrap();
    }
    let entity = app.document().entities.values().next().unwrap();
    let Geometry::Mesh(mesh) = &entity.geometry else { panic!("expected a mesh pearl") };
    let triangles: Vec<_> = mesh.faces.iter().enumerate().flat_map(|(i,f)|
        f[1..].windows(2).map(move |p|([f[0],p[0],p[1]],i as u32))).collect();
    let positions: Vec<_> = mesh.vertices.iter().map(|p|p.map(|x|x as f32)).collect();
    let groups = lamynus_core::gem::dome_shading_groups(&mesh.vertices,&triangles,GemCut::Pearl).unwrap();
    let flat = lamynus_render::normals::smooth_faces(positions.clone(),&triangles);
    let smooth = lamynus_render::normals::smooth_faces(positions,&groups);
    assert!(smooth.positions.len()<flat.positions.len());
    assert_eq!(smooth.indices.len(),flat.indices.len());
    for (&a,&b) in smooth.indices.iter().zip(&flat.indices) {
        assert_eq!(smooth.positions[a as usize],flat.positions[b as usize]);
        let n=smooth.normals[a as usize];
        assert!((n.iter().map(|x|x*x).sum::<f32>()-1.).abs()<1e-4);
    }
}

#[test]
fn loader_restores_saved_custom_profile_and_builder_parameters() {
    use lamynus_core::{gem::{CustomGemParams, GemRecord, GemSpec}, gem_edits::{GemStyle, GemStyleStore}};
    let params = CustomGemParams { facet_count: 12, crown_angle_deg: 32., crown_height_mm: 0.8,
        girdle_mm: 0.12, pavilion_depth_mm: 1.7, pavilion_rows: 3, bulge: 0.2 };
    let profile = [[-2., -1.], [1., -1.2], [2., 0.], [1., 1.2], [-2., 1.]];
    let spec = GemSpec::from_profile(&profile, GemCut::Gem, &params).unwrap();
    let mut store = GemStyleStore::new();
    store.insert(GemStyle::from_record("Custom outline", &GemRecord::new(spec.clone()))).unwrap();
    let saved = GemStyleStore::from_json(&store.to_json().unwrap()).unwrap();
    let mut controller = controller();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_session_mut().unwrap();
    session.custom_styles = saved.styles;
    session.load_custom_style("Custom outline").unwrap();
    assert_eq!(session.spec().unwrap(), spec);
    let preview = session.preview().unwrap().mesh;
    controller.submit("BRep=No").unwrap();
    controller.submit("").unwrap();
    let entity = controller.document().entities.values().next().unwrap();
    assert_eq!(gem_record(entity).unwrap().spec, spec);
    assert_eq!(entity.geometry, Geometry::Mesh(preview));
    controller.undo().unwrap();
    assert!(controller.document().entities.is_empty());

    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    let session = controller.gem_session_mut().unwrap();
    session.custom_styles = store.styles;
    session.load_custom_style("Custom outline").unwrap();
    controller.submit("Shape=Cushion").unwrap();
    assert!(controller.gem_session().unwrap().spec().unwrap().profile.is_none());

    let existing = GemRecord::new(GemSpec::round(3., 1.8).unwrap()).entity(None).unwrap();
    let id = existing.id;
    let mut document = Document::new("replace custom gem");
    document.entities.insert(id, existing);
    let mut replacement = Controller::new(document, Limits::default()).unwrap();
    replacement.select_objects(&[id]).unwrap();
    replacement.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    let session = replacement.gem_session_mut().unwrap();
    session.custom_styles = vec![GemStyle::from_record("Custom outline", &GemRecord::new(spec))];
    session.load_custom_style("Custom outline").unwrap();
    session.keep_original = true;
    let resized = session.spec().unwrap();
    assert!(resized.profile.is_some());
    assert!((resized.length_mm - 3.).abs() < 1e-9 && (resized.width_mm - 3.).abs() < 1e-9);
    assert!((resized.depth_mm() - 1.8).abs() < 1e-9);
    replacement.submit("BRep=No").unwrap();
    replacement.submit("").unwrap();
    assert_eq!(gem_record(&replacement.document().entities[&id]).unwrap().spec, resized);
    replacement.undo().unwrap();
    assert!(gem_record(&replacement.document().entities[&id]).unwrap().spec.profile.is_none());
}

#[test]
fn loader_preserves_selected_custom_gem_and_rejects_changed_source() {
    use lamynus_core::{gem::{CustomGemParams, GemRecord, GemSpec}, geometry::Transform};
    let params = CustomGemParams { facet_count: 12, crown_angle_deg: 32., crown_height_mm: 0.8,
        girdle_mm: 0.12, pavilion_depth_mm: 1.7, pavilion_rows: 3, bulge: 0.2 };
    let spec = GemSpec::from_profile(&[[-2., -1.], [1., -1.2], [2., 0.], [1., 1.2], [-2., 1.]],
        GemCut::Gem, &params).unwrap();
    let mut gem = GemRecord::new(spec.clone()).entity(None).unwrap();
    gem.placement = Transform([[0., -1., 0., 3.], [1., 0., 0., 2.], [0., 0., 1., 1.], [0., 0., 0., 1.]]);
    let id = gem.id;
    let mut document = Document::new("custom loader source");
    document.entities.insert(id, gem);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let before = controller.document().entities[&id].clone();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_session().unwrap().spec().unwrap(), spec);
    assert_eq!(controller.gem_world_preview().unwrap().placement, before.placement);
    controller.submit("BRep=No").unwrap();
    controller.submit("").unwrap();
    assert_eq!(gem_record(&controller.document().entities[&id]).unwrap().spec, spec);
    assert_eq!(controller.document().entities[&id].placement, before.placement);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&id], before);

    controller.select_objects(&[id]).unwrap();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    controller.numeric_move([1., 0., 0.]).unwrap();
    assert!(controller.gem_world_preview().is_none());
    let changed = controller.document().clone();
    assert!(controller.submit("").is_err());
    assert_eq!(controller.document(), &changed);

    let mut document = Document::new("stale loader panel");
    document.entities.insert(id, before);
    let mut app = lamynus_app::ui::MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    app.controller.numeric_move([1., 0., 0.]).unwrap();
    let context = eframe::egui::Context::default();
    let mut visible = false;
    for _ in 0..3 {
        let input = eframe::egui::RawInput { screen_rect: Some(eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO, eframe::egui::vec2(1280., 900.))), ..Default::default() };
        let mut output = context.run_ui(input, |ui| app.show(ui));
        visible |= output.shapes.iter().any(|item| matches!(&item.shape,
            eframe::egui::Shape::Text(text) if text.galley.job.text == "Selected gem changed; cancel and reopen Gem Loader."));
        output.textures_delta.clear();
    }
    assert!(visible, "stale source must be explained in the panel");
}

fn with_gem_layer() -> (
    Controller,
    lamynus_core::identity::LayerId,
    lamynus_core::identity::LayerId,
) {
    gem_layer_controller(false)
}

fn with_locked_gem_layer() -> (Controller, lamynus_core::identity::LayerId) {
    let (controller, gem, curve) = gem_layer_controller(true);
    let _ = curve;
    (controller, gem)
}

fn gem_layer_controller(
    locked: bool,
) -> (
    Controller,
    lamynus_core::identity::LayerId,
    lamynus_core::identity::LayerId,
) {
    let mut document = Document::new("gems");
    let mut gem = Layer::preset(PresetSlot::new(5).unwrap());
    gem.locked = locked;
    let curve = Layer::preset(PresetSlot::new(1).unwrap());
    let (gem_id, curve_id) = (gem.id, curve.id);
    document.layer_order = vec![gem_id, curve_id];
    document.layers.insert(gem_id, gem);
    document.layers.insert(curve_id, curve);
    document.current_layer = Some(curve_id);
    let controller = Controller::new(document, Limits::default()).expect("controller");
    (controller, gem_id, curve_id)
}

fn last_entity(controller: &Controller) -> ObjectId {
    *controller
        .document()
        .entities
        .keys()
        .next_back()
        .expect("an entity")
}

fn only_gem(controller: &Controller) -> ObjectId {
    let ids: Vec<ObjectId> = controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record(entity).is_some())
        .map(|entity| entity.id)
        .collect();
    assert_eq!(ids.len(), 1, "exactly one gem");
    ids[0]
}

fn add_round_gem(controller: &mut Controller) -> ObjectId {
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader starts");
    controller.submit("Size=6.5").expect("size");
    controller.submit("Depth=3.95").expect("depth");
    controller.submit("").expect("apply");
    only_gem(controller)
}

#[cfg(feature = "occt-brep")]
#[test]
fn loader_brep_has_save_evidence_after_creation_and_redo() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    assert!(matches!(controller.document().entities[&id].geometry, Geometry::Brep(_)));
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
    controller.undo().unwrap();
    controller.redo().unwrap();
    controller.capture_brep_save_sources(lamynus_core::budget::Usage::default()).unwrap();
}

fn circle_document(z_tilted: bool) -> Document {
    let mut document = Document::new("custom");
    let y = if z_tilted {
        [
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
        ]
    } else {
        [0.0, 1.0, 0.0]
    };
    let curve = Curve::Circle {
        center: [0.0, 0.0, 0.0],
        x: [1.0, 0.0, 0.0],
        y,
        radius: 3.0,
        domain: [0.0, std::f64::consts::TAU],
        angle_domain: None,
    };
    let entity = Entity::new("profile", Geometry::Curve(curve), None);
    document.entities.insert(entity.id, entity);
    document
}

#[test]
fn the_loader_previews_without_creating_an_object_and_cancel_leaves_no_phantom() {
    let mut controller = controller();
    let before = controller.document().revision;
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    assert!(controller.prompt().contains("Gem Loader"));
    assert!(controller.document().entities.is_empty());
    assert_eq!(controller.document().revision, before);
    let preview = controller.gem_preview().expect("preview");
    assert!(preview.closed);
    assert!(preview.volume_mm3 > 0.0);
    assert!(controller.gem_cancel());
    assert!(controller.document().entities.is_empty());
    assert_eq!(controller.document().revision, before);
    assert!(!controller.is_running());
}

#[test]
fn applying_the_loader_inserts_one_gem_in_one_transaction_and_undo_restores() {
    let mut controller = controller();
    let journal = controller.coordinator().undo_len();
    let id = add_round_gem(&mut controller);
    assert_eq!(controller.coordinator().undo_len(), journal + 1);
    let entity = &controller.document().entities[&id];
    let record = gem_record(entity).expect("gem payload");
    assert_eq!(record.spec.shape, GemShape::Round);
    assert_eq!(record.spec.cut, GemCut::Diamond);
    assert!((record.spec.length_mm - 6.5).abs() < 1.0e-9);
    assert!((record.spec.width_mm - 6.5).abs() < 1.0e-9);
    assert!((record.spec.depth_mm() - 3.95).abs() < 1.0e-9);

    controller.undo().expect("undo");
    assert!(controller.document().entities.is_empty());
    controller.redo().expect("redo");
    assert!(
        controller.document().entities.contains_key(&id),
        "redo keeps the identity"
    );
}

#[test]
fn loader_options_change_the_cut_shape_size_and_depth() {
    let mut controller = controller();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("Shape=Oval").expect("shape");
    controller.submit("Size=8x6").expect("size");
    controller.submit("Depth=4.2").expect("depth");
    let spec = controller.gem_session().unwrap().spec().unwrap();
    assert_eq!(spec.shape, GemShape::Oval);
    assert!((spec.length_mm - 8.0).abs() < 1.0e-9);
    assert!((spec.width_mm - 6.0).abs() < 1.0e-9);
    assert!((spec.depth_mm() - 4.2).abs() < 1.0e-9);
    controller.submit("Cut=Cabochon").expect("cut");
    assert_eq!(controller.gem_session().unwrap().cut, GemCut::Cabochon);
    // A cabochon has a dome and no pavilion depth.
    let spec = controller.gem_session().unwrap().spec().unwrap();
    assert_eq!(spec.pavilion_depth_mm, 0.0);
    controller.submit("").expect("apply");
    let record = gem_record_in(controller.document(), only_gem(&controller)).unwrap();
    assert_eq!(record.spec.cut, GemCut::Cabochon);
    assert!(record.spec.crown_height_mm > 0.0);
}

#[test]
fn gem_palette_reuses_groups_across_reopen_and_spills_into_user_layers() {
    let mut c = controller();
    fn place(c: &mut Controller, shape: &str, size: &str, material: &str) -> u8 {
        let before: BTreeSet<_> = c.document().entities.keys().copied().collect();
        c.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
        for option in [format!("Shape={shape}"), format!("Size={size}"), format!("Material={material}"), "BRep=No".into()] {
            c.submit(&option).unwrap();
        }
        c.submit("").unwrap();
        let entity = c.document().entities.values().find(|e| !before.contains(&e.id)).unwrap();
        assert!(entity.attributes.color.is_none());
        c.document().layers[&entity.attributes.layer.unwrap()].preset_slot.unwrap().number()
    }
    assert_eq!(place(&mut c, "Round", "3", "Diamond"),5);
    assert_eq!(place(&mut c, "Round", "4", "Diamond"),6);
    assert_eq!(place(&mut c, "Round", "3.000", "Diamond"),5);
    assert_eq!(place(&mut c, "Round", "3", "Ruby"),7);
    assert_eq!(place(&mut c, "Oval", "4x3", "Diamond"),8);
    let limits = Limits::default();
    let bytes = lamynus_archive::Archive::encode(c.document(), &limits).unwrap();
    let reopened = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
    let mut c = Controller::new(reopened, limits).unwrap();
    let before = c.document().layers.len();
    assert_eq!(place(&mut c, "Round", "5", "Diamond"),9);
    c.undo().unwrap();
    assert_eq!(c.document().layers.len(),before);
    c.redo().unwrap();
    assert_eq!(place(&mut c, "Round", "5", "Diamond"),9);
    assert_eq!(place(&mut c, "Round", "3", "Diamond"),5);
    assert_eq!(place(&mut c, "Round", "6", "Diamond"),10);
    let colors: Vec<_> = (5..=8).map(|slot| c.document().layers.values().find(|l| l.preset_slot.map(|s|s.number())==Some(slot)).unwrap().color).collect();
    assert_eq!(colors, [[0,60,160,255],[65,120,205,255],[130,180,250,255],[175,208,255,255]]);
}

#[test]
fn loader_size_selection_tracks_the_dial_page_boundaries() {
    let mut controller = controller();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    for (command, index, page) in [
        ("Size=1", 0, 1),
        ("Size=3.4", 22, 1),
        ("Size=3.5", 23, 2),
        ("Size=6.8", 43, 2),
        ("Size=7", 44, 3),
        ("Size=6.8", 43, 3),
        ("Size=11.2", 64, 3),
    ] {
        controller.submit(command).unwrap();
        let session = controller.gem_session().unwrap();
        assert_eq!(session.size_index, index);
        assert_eq!(session.size_page, page);
    }
    controller.submit("Shape=Oval").unwrap();
    controller.submit("Size=6×4").unwrap();
    let spec = controller.gem_session().unwrap().spec().unwrap();
    assert_eq!([spec.length_mm, spec.width_mm], [6.0, 4.0]);
    assert!((spec.depth_mm() - 2.449197025885012).abs() < 1.0e-12);
    controller.submit("Percentage=60").unwrap();
    let spec = controller.gem_session().unwrap().spec().unwrap();
    assert_eq!([spec.length_mm, spec.width_mm], [6.0, 4.0]);
    assert!((spec.depth_mm() - 2.4).abs() < 1.0e-12);
}

#[test]
fn a_bad_loader_option_is_refused_and_the_session_stays_open() {
    let mut controller = controller();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    assert!(controller.submit("Size=999").is_err());
    assert!(
        controller.is_running(),
        "a refusal must not close the loader"
    );
    assert!(controller.submit("Depth=0").is_err());
    assert!(controller.submit("Shape=Blob").is_err());
    assert!(controller.submit("Unknown=1").is_err());
    assert!(controller.document().entities.is_empty());
    controller.submit("Cancel").expect("cancel");
    assert!(!controller.is_running());
}

#[test]
fn keep_original_size_keeps_the_replaced_gems_dimensions() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("KeepOriginal=Yes").expect("keep");
    controller.submit("Shape=Oval").expect("shape");
    controller.submit("").expect("apply");
    let record = gem_record_in(controller.document(), id).unwrap();
    assert_eq!(record.spec.shape, GemShape::Oval);
    assert!((record.spec.length_mm - 6.5).abs() < 1.0e-9);
    assert!((record.spec.width_mm - 6.5).abs() < 1.0e-9);
    assert!((record.spec.depth_mm() - 3.95).abs() < 1.0e-9);
}

#[test]
fn replacing_a_selected_gem_keeps_the_object_and_gem_identity() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let gem_id = gem_record(&controller.document().entities[&id])
        .unwrap()
        .gem_id;
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("Shape=Emerald").expect("shape");
    controller.submit("Length=9").expect("length");
    controller.submit("Width=7").expect("width");
    controller.submit("Depth=4.5").expect("depth");
    controller.submit("").expect("apply");
    assert_eq!(controller.document().entities.len(), 1);
    let entity = &controller.document().entities[&id];
    let record = gem_record(entity).unwrap();
    assert_eq!(record.gem_id, gem_id, "the GemId is stable");
    assert!((record.spec.length_mm - 9.0).abs() < 1.0e-9);
    assert!(is_gem_body(&entity.geometry));
    controller.undo().expect("undo");
    let record = gem_record(&controller.document().entities[&id]).unwrap();
    assert_eq!(record.spec.shape, GemShape::Round);
}

#[test]
fn gems_route_to_the_gem_layer_default_even_from_another_current_layer() {
    let (mut controller, gem_layer, curve_layer) = with_gem_layer();
    assert_eq!(controller.document().current_layer, Some(curve_layer));
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("").expect("apply");
    let id = only_gem(&controller);
    assert_eq!(
        controller.document().entities[&id].attributes.layer,
        Some(gem_layer),
        "the Gem 01 layer is the routed default"
    );
}

#[test]
fn a_locked_gem_layer_refuses_creation_and_property_edit() {
    let (mut controller, _gem_layer) = with_locked_gem_layer();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    let error = controller.submit("").expect_err("locked layer");
    assert_eq!(error, lamynus_core::Error::Invalid("gem layer locked"));
    assert!(controller.document().entities.is_empty());
    controller.submit("Cancel").expect("cancel");
}

#[test]
fn the_emerald_builder_commits_the_requested_dimensions() {
    let mut controller = controller();
    controller
        .dispatch(EMERALD, InvocationOrigin::Cmd)
        .expect("emerald");
    controller.submit("Length=9").expect("length");
    controller.submit("Width=7").expect("width");
    controller.submit("Corner=1.5").expect("corner");
    controller.submit("Depth=4.5").expect("depth");
    controller.submit("Girdle=0.2").expect("girdle");
    controller.submit("").expect("apply");
    let record = gem_record_in(controller.document(), only_gem(&controller)).unwrap();
    assert_eq!(record.spec.shape, GemShape::Emerald);
    assert!((record.spec.length_mm - 9.0).abs() < 1.0e-9);
    assert!((record.spec.width_mm - 7.0).abs() < 1.0e-9);
    assert!((record.spec.corner_mm - 1.5).abs() < 1.0e-9);
    assert!((record.spec.depth_mm() - 4.5).abs() < 1.0e-9);
    assert!((record.spec.girdle_mm - 0.2).abs() < 1.0e-9);
    let extents = record.spec;
    assert!(extents.validate().is_ok());
}

#[test]
fn the_baguette_builder_refuses_a_degenerate_girdle_and_an_oversized_corner() {
    let mut controller = controller();
    controller
        .dispatch(BAGUETTE, InvocationOrigin::Cmd)
        .expect("baguette");
    assert!(controller.submit("Girdle=0").is_err());
    assert!(controller.is_running());
    assert!(controller.submit("Corner=9").is_err());
    controller.submit("Corner=0.4").expect("corner");
    controller.submit("").expect("apply");
    let record = gem_record_in(controller.document(), only_gem(&controller)).unwrap();
    assert_eq!(record.spec.shape, GemShape::Baguette);
    assert!((record.spec.corner_mm - 0.4).abs() < 1.0e-9);
}

#[test]
fn the_custom_builder_uses_a_closed_planar_profile() {
    let document = circle_document(false);
    let profile_id = *document.entities.keys().next().unwrap();
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[profile_id]).expect("select");
    controller
        .dispatch(CUSTOM, InvocationOrigin::Cmd)
        .expect("custom");
    let session = controller.gem_session().unwrap();
    assert_eq!(session.profile.as_ref().unwrap().len(), 63);
    controller.submit("").expect("apply");
    let id = only_gem(&controller);
    let record = gem_record_in(controller.document(), id).unwrap();
    assert!(record.spec.profile.is_some());
    assert!(
        (record.spec.length_mm - 6.0).abs() < 2.0e-3,
        "length {}",
        record.spec.length_mm
    );
    assert!(
        (record.spec.width_mm - 6.0).abs() < 6.0e-3,
        "width {}",
        record.spec.width_mm
    );
}

#[test]
fn the_custom_builder_refuses_an_open_or_non_planar_curve() {
    let mut document = Document::new("open");
    let line = Entity::new(
        "open",
        Geometry::Curve(Curve::Line {
            start: [0.0, 0.0, 0.0],
            end: [5.0, 0.0, 0.0],
            domain: [0.0, 1.0],
        }),
        None,
    );
    let line_id = line.id;
    document.entities.insert(line_id, line);
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[line_id]).expect("select");
    let error = controller
        .dispatch(CUSTOM, InvocationOrigin::Cmd)
        .expect_err("open profile");
    assert_eq!(
        error,
        lamynus_core::Error::Invalid("custom gem profile is not closed")
    );

    let document = circle_document(true);
    let id = *document.entities.keys().next().unwrap();
    let mut controller = Controller::new(document, Limits::default()).expect("controller");
    controller.select_objects(&[id]).expect("select");
    let error = controller
        .dispatch(CUSTOM, InvocationOrigin::Cmd)
        .expect_err("tilted profile");
    assert_eq!(
        error,
        lamynus_core::Error::Invalid("custom gem profile must be planar")
    );
}

#[test]
fn the_positioner_moves_and_rotates_the_instance_in_place() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let before = controller.document().entities[&id].placement;
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect("positioner");
    controller.submit("Move=5,0,0").expect("move");
    controller.submit("Rotate=0,0,90").expect("rotate");
    controller.submit("").expect("apply");
    assert_eq!(controller.document().entities.len(), 1);
    let entity = &controller.document().entities[&id];
    assert!((entity.placement.0[0][3] - (before.0[0][3] + 5.0)).abs() < 1.0e-9);
    assert!(
        entity.placement.0[1][0] > 0.99,
        "90 deg about Z maps X to Y"
    );
    assert!(is_gem_body(&entity.geometry));
    controller.undo().expect("undo");
    assert_eq!(controller.document().entities[&id].placement, before);
}

#[test]
fn positioner_duplicate_and_transform_survive_save_reopen() {
    let source = lamynus_core::gem::GemRecord::new(lamynus_core::gem::GemSpec::round(4., 2.6).unwrap())
        .entity(None).unwrap();
    let id = source.id;
    let mut document = Document::new("positioner archive");
    document.entities.insert(id, source);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Duplicate=Yes", "Move=5,0,0", "Rotate=0,0,90", "Scale=1.5"] {
        controller.submit(option).unwrap();
    }
    controller.submit("").unwrap();
    let copy = *controller.document().entities.keys().find(|object| **object != id).unwrap();
    let placement = controller.document().entities[&copy].placement;
    let copy_id = gem_record_in(controller.document(), copy).unwrap().gem_id;
    let Geometry::Instance(definition) = controller.document().entities[&copy].geometry else { panic!("expected shared definition") };
    let path = std::env::temp_dir().join(format!("lamynus-positioner-{}.lamx", ObjectId::new()));
    controller.save_archive_for_batch(&path).unwrap();
    let reopened = Controller::from_file(&path, Limits::default());
    std::fs::remove_file(&path).unwrap();
    let mut reopened = reopened.unwrap();
    assert_eq!(reopened.document().entities[&copy].placement, placement);
    assert_eq!(gem_record_in(reopened.document(), copy).unwrap().gem_id, copy_id);
    assert_eq!(instance_count(reopened.document(), definition), 2);
    reopened.select_objects(&[copy]).unwrap();
    reopened.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    reopened.submit("Move=1,0,0").unwrap();
    reopened.submit("").unwrap();
    assert_ne!(reopened.document().entities[&copy].placement, placement);
    reopened.undo().unwrap();
    assert_eq!(reopened.document().entities[&copy].placement, placement);
}

#[test]
fn the_positioner_duplicates_with_one_shared_definition() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let original = controller.document().entities[&id].clone();
    let journal = controller.coordinator().undo_len();
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect("positioner");
    controller.submit("Duplicate=Yes").expect("duplicate");
    controller.submit("").expect("apply");
    assert_eq!(controller.document().entities.len(), 2);
    assert_eq!(controller.document().definitions.len(), 1);
    assert_eq!(controller.coordinator().undo_len(), journal + 1);
    let definition = *controller.document().definitions.keys().next().unwrap();
    let target = &controller.document().entities[&id];
    assert!(matches!(target.geometry, Geometry::Instance(value) if value == definition));
    assert_eq!(controller.document().definitions[&definition].members[0].geometry, original.geometry);
    let copy = controller.document().entities.values().find(|entity| entity.id != id).unwrap();
    assert_eq!(copy.placement, original.placement);
    assert_ne!(gem_record(copy).unwrap().gem_id, gem_record(target).unwrap().gem_id);
    assert_eq!(instance_count(controller.document(), definition), 2);
    controller.undo().expect("undo");
    assert!(controller.document().definitions.is_empty());
    assert!(matches!(
        controller.document().entities[&id].geometry,
        Geometry::Mesh(_) | Geometry::Brep(_)
    ));
}

#[test]
fn positioner_duplicate_applies_transform_and_can_duplicate_an_instance_again() {
    let mut controller = controller();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("BRep=No").unwrap();
    controller.submit("").unwrap();
    let source = only_gem(&controller);
    let mut document = controller.document().clone();
    document.entities.get_mut(&source).unwrap().attributes.color = Some([17, 81, 132, 255]);
    controller = Controller::new(document, Limits::default()).unwrap();
    let initial = controller.document().entities[&source].placement;
    controller.select_objects(&[source]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Duplicate=Yes", "Move=5,0,0", "Rotate=0,0,90", "Scale=1.5"] {
        controller.submit(option).unwrap();
    }
    let preview = controller.gem_preview().unwrap();
    controller.submit("").unwrap();
    let copy = *controller.document().entities.keys().find(|id| **id != source).unwrap();
    let copy_entity = &controller.document().entities[&copy];
    assert_eq!(copy_entity.attributes, controller.document().entities[&source].attributes);
    assert_eq!(controller.document().entities[&source].placement, initial);
    assert!((copy_entity.placement.0[0][3] - initial.0[0][3] - 5.).abs() < 1e-9);
    assert!((copy_entity.placement.0[1][0] - 1.5).abs() < 1e-9);
    let Geometry::Instance(definition) = copy_entity.geometry else { panic!("shared instance") };
    let Geometry::Mesh(member) = &controller.document().definitions[&definition].members[0].geometry else { panic!("mesh") };
    let width = |vertices: &[[f64; 3]]| {
        let (lo, hi) = vertices.iter().map(|p| p[0]).fold((f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), x| (lo.min(x), hi.max(x)));
        hi - lo
    };
    assert!((width(&member.vertices) * 1.5 - width(&preview.mesh.vertices)).abs() < 1e-8);
    let first_record = gem_record(copy_entity).unwrap().gem_id;
    let original_copy_transform = copy_entity.placement;
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Scale=2").unwrap();
    controller.submit("").unwrap();
    assert!((controller.document().entities[&copy].placement.0[1][0] - 3.).abs() < 1e-9);
    assert_eq!(controller.document().entities[&source].placement, initial);
    assert_eq!(controller.document().definitions.len(), 1);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&copy].placement, original_copy_transform);
    controller.select_objects(&[copy]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Duplicate=Yes").unwrap();
    controller.submit("").unwrap();
    assert_eq!(controller.document().definitions.len(), 1);
    assert_eq!(instance_count(controller.document(), definition), 3);
    assert!(controller.document().entities.values().all(|entity| entity.attributes.color == Some([17, 81, 132, 255])));
    assert_eq!(controller.document().entities.values().filter_map(gem_record).map(|r| r.gem_id).collect::<BTreeSet<_>>().len(), 3);
    assert_eq!(gem_record(&controller.document().entities[&copy]).unwrap().gem_id, first_record);
    controller.undo().unwrap();
    assert_eq!(instance_count(controller.document(), definition), 2);
    controller.undo().unwrap();
    assert!(controller.document().definitions.is_empty());
}

#[test]
fn positioner_uses_the_nested_gem_center_and_frame() {
    use lamynus_core::{gem::{GemInstance, GemRecord, GemSpec}, geometry::Transform, model::Definition};
    let mut leaf = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
    #[cfg(feature = "test-fixtures")]
    let vertex = match &leaf.geometry { Geometry::Mesh(mesh) => mesh.vertices[0], _ => unreachable!() };
    leaf.placement = GemInstance::transform([3., 0., 0.], [0., 0., 90.], 1.).unwrap();
    let leaf_transform = leaf.placement;
    let inner = Definition::new("inner gem", vec![leaf]);
    let mut member = Entity::new("nested", Geometry::Instance(inner.id), None);
    member.placement = Transform::translation([0., 2., 0.]);
    let member_transform = member.placement;
    let outer = Definition::new("outer gem", vec![member]);
    let mut root = Entity::new("root", Geometry::Instance(outer.id), None);
    root.placement = Transform::translation([10., 0., 0.]);
    let id = root.id;
    let mut document = Document::with_template_tolerance("nested positioner");
    document.definitions.insert(inner.id, inner);
    document.definitions.insert(outer.id, outer);
    document.entities.insert(id, root);
    #[cfg(feature = "test-fixtures")]
    let preview_document = document.clone();
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_session().unwrap().origin, [13., 2., 0.]);
    for option in ["Move=1,0,0", "Rotate=90,0,0", "Scale=2"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    let world = controller.document().entities[&id].placement.compose(member_transform).unwrap().compose(leaf_transform).unwrap();
    let center = world.point([0.; 3]).unwrap();
    assert!((center[0] - 14.).abs() < 1e-8 && (center[1] - 2.).abs() < 1e-8 && center[2].abs() < 1e-8);
    assert!((world.0[2][1] - 2.).abs() < 1e-8);
    #[cfg(feature = "test-fixtures")]
    {
        use eframe::egui;
        use lamynus_app::ui::MatrixApp;
        use lamynus_scene::{camera::Viewport, workspace::ViewId};
        let mut app = MatrixApp::new(preview_document).unwrap();
        app.controller.select_objects(&[id]).unwrap();
        app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
        for option in ["Move=1,0,0", "Rotate=90,0,0", "Scale=2"] { app.controller.submit(option).unwrap(); }
        let context = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
        let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
        let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
        let projected = view.camera.project(world.point(vertex).unwrap(), viewport).unwrap().unwrap().screen;
        let expected = egui::pos2(projected[0] as f32, projected[1] as f32);
        let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
            |ui| app.test_gem_preview_ui(ui, &view, viewport, rect));
        let found = output.shapes.iter().any(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
            _ => false,
        });
        output.textures_delta.clear();
        assert!(found, "nested preview vertex must match the committed source");
    }
    controller.undo().unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Duplicate=Yes", "Move=1,0,0", "Scale=2"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    assert_eq!(controller.document().definitions.len(), 2);
    let copy = controller.document().entities.values().find(|entity| entity.id != id).unwrap();
    let center = copy.placement.compose(member_transform).unwrap().compose(leaf_transform).unwrap().point([0.; 3]).unwrap();
    assert!((center[0] - 14.).abs() < 1e-8 && (center[1] - 2.).abs() < 1e-8);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 1);
}

#[test]
fn positioner_plus_stages_multiple_group_copies_and_one_undo() {
    use lamynus_core::gem::{GemRecord, GemSpec};
    let mut document = Document::with_template_tolerance("positioner plus copies");
    let mut ids = Vec::new();
    for x in [-2., 2.] {
        let mut gem = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
        gem.placement = lamynus_core::geometry::Transform::translation([x, 0., 0.]);
        ids.push(gem.id);
        document.entities.insert(gem.id, gem);
    }
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    let original = controller.document().entities.clone();
    controller.select_objects(&ids).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Move=1,0,0", "+", "Move=4,0,0", "+", "Move=7,0,0"] {
        controller.submit(option).unwrap();
    }
    assert_eq!(controller.gem_session().unwrap().positioner_snapshots.len(), 2);
    assert_eq!(controller.document().entities, original);
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 6);
    assert_eq!(controller.document().definitions.len(), 2);
    let mut xs: Vec<_> = controller.document().entities.values().map(|entity| entity.placement.0[0][3]).collect();
    xs.sort_by(f64::total_cmp);
    assert_eq!(xs, [-1., 2., 3., 5., 6., 9.]);
    assert_eq!(controller.document().entities.values().filter_map(gem_record).map(|record| record.gem_id).collect::<BTreeSet<_>>().len(), 6);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, original);
    assert!(controller.document().definitions.is_empty());
    controller.redo().unwrap();
    assert_eq!(controller.document().entities.len(), 6);
}

#[test]
fn positioner_moves_and_duplicates_a_group_atomically() {
    use lamynus_core::gem::{GemRecord, GemSpec};
    let mut first = GemRecord::new(GemSpec::round(2., 1.3).unwrap()).entity(None).unwrap();
    let mut second = GemRecord::new(GemSpec::round(3., 1.95).unwrap()).entity(None).unwrap();
    first.placement = lamynus_core::geometry::Transform::translation([-2., 0., 0.]);
    second.placement = lamynus_core::geometry::Transform::translation([2., 0., 0.]);
    let (a, b) = (first.id, second.id);
    let mut doc = Document::with_template_tolerance("positioner group");
    doc.entities.insert(a, first);
    doc.entities.insert(b, second);
    let mut controller = Controller::new(doc, Limits::default()).unwrap();
    let original = controller.document().entities.clone();
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    assert_eq!(controller.gem_session().unwrap().positioner_targets.len(), 2);
    for option in ["Move=5,0,0", "Rotate=0,0,90", "Scale=2"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    for (id, y) in [(a, -4.), (b, 4.)] {
        let point = controller.document().entities[&id].placement.point([0.; 3]).unwrap();
        assert!((point[0] - 5.).abs() < 1e-9 && (point[1] - y).abs() < 1e-9);
    }
    controller.undo().unwrap();
    assert_eq!(controller.document().entities, original);
    controller.select_objects(&[a, b]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Duplicate=Yes", "Move=5,0,0"] { controller.submit(option).unwrap(); }
    controller.submit("").unwrap();
    assert_eq!(controller.document().entities.len(), 4);
    assert_eq!(controller.document().definitions.len(), 2);
    assert_eq!(controller.document().entities.values().filter_map(gem_record).map(|record| record.gem_id).collect::<BTreeSet<_>>().len(), 4);
    assert_eq!(controller.document().entities[&a].placement, original[&a].placement);
    assert_eq!(controller.document().entities[&b].placement, original[&b].placement);
    controller.undo().unwrap();
    assert!(controller.document().definitions.is_empty());
    assert_eq!(controller.document().entities, original);
}

#[test]
fn positioner_scales_the_existing_mesh_and_preserves_gem_metadata() {
    use lamynus_core::{gem::{GemRecord, GemSpec}, geometry::Mesh};
    let mut record = GemRecord::new(GemSpec::round(4., 2.6).unwrap());
    record.carat = Some(0.75);
    let mut entity = record.entity(None).unwrap();
    entity.geometry = Geometry::Mesh(Mesh {
        vertices: vec![[-2., -2., 0.], [2., -2., 0.], [0., 2., 0.], [0., 0., 2.]],
        faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
        normals: vec![], colors: vec![], corner_uvs: vec![],
    });
    let id = entity.id;
    let before = entity.clone();
    let mut document = Document::with_template_tolerance("positioner edited mesh");
    document.entities.insert(id, entity);
    let mut controller = Controller::new(document, Limits::default()).unwrap();
    controller.select_objects(&[id]).unwrap();
    controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Scale=1.5").unwrap();
    controller.submit("").unwrap();
    let after = &controller.document().entities[&id];
    let (Geometry::Mesh(original), Geometry::Mesh(scaled)) = (&before.geometry, &after.geometry) else { panic!("mesh") };
    assert_eq!(scaled.faces, original.faces);
    for (a, b) in original.vertices.iter().zip(&scaled.vertices) {
        for axis in 0..3 { assert!((a[axis] * 1.5 - b[axis]).abs() < 1e-9); }
    }
    let result = gem_record(after).unwrap();
    assert!((result.spec.length_mm - 6.).abs() < 1e-9);
    assert!((result.spec.girdle_mm - record.spec.girdle_mm * 1.5).abs() < 1e-9);
    assert!((result.carat.unwrap() - 0.75 * 1.5_f64.powi(3)).abs() < 1e-9);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities[&id], before);
}

#[test]
#[cfg(feature = "test-fixtures")]
fn positioner_handles_follow_the_rotated_gem_local_axes() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::gem::{GemInstance, GemRecord, GemSpec};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut gem = GemRecord::new(GemSpec::round(3., 1.95).unwrap()).entity(None).unwrap();
    gem.placement = GemInstance::transform([0.; 3], [0., 0., 90.], 1.).unwrap();
    let id = gem.id;
    let mut document = Document::with_template_tolerance("local positioner axes");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    let app = std::cell::RefCell::new(app);
    let view_id = ViewId::LookingDown;
    let view = app.borrow().controller.workspace.views[&view_id].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let context = egui::Context::default();
    let frame = |events| {
        let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), events, ..Default::default() },
            |ui| app.borrow_mut().test_gem_positioner_handles_ui(ui, view_id, &view, viewport, rect));
        output.textures_delta.clear();
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
        pressed, modifiers: egui::Modifiers::NONE };
    frame(vec![]);
    let handle = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "PositionerMoveX")))).unwrap().center();
    let p0 = view.camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
    let p1 = view.camera.project([0., 1., 0.], viewport).unwrap().unwrap().screen;
    let delta = egui::vec2((p1[0] - p0[0]) as f32, (p1[1] - p0[1]) as f32);
    frame(vec![egui::Event::PointerMoved(handle), button(handle, true)]);
    frame(vec![egui::Event::PointerMoved(handle + delta)]);
    frame(vec![button(handle + delta, false)]);
    let moved = app.borrow().controller.gem_session().unwrap().moved;
    assert!(moved[0].abs() < 1e-8 && (moved[1] - 1.).abs() < 3e-6, "moved: {moved:?}");
    app.borrow_mut().controller.submit("Rotate=0,0,90").unwrap();
    frame(vec![]);
    let handle = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "PositionerMoveX")))).unwrap().center();
    let p2 = view.camera.project([-1., 0., 0.], viewport).unwrap().unwrap().screen;
    let delta = egui::vec2((p2[0] - p0[0]) as f32, (p2[1] - p0[1]) as f32) * 0.5;
    frame(vec![egui::Event::PointerMoved(handle), button(handle, true)]);
    frame(vec![egui::Event::PointerMoved(handle + delta)]);
    frame(vec![button(handle + delta, false)]);
    let moved = app.borrow().controller.gem_session().unwrap().moved;
    assert!((moved[0] + 0.5).abs() < 3e-6 && (moved[1] - 1.).abs() < 3e-6, "moved after rotation: {moved:?}");
    app.borrow_mut().controller.submit("Rotate=90,0,90").unwrap();
    app.borrow_mut().controller.submit("").unwrap();
    let transform = app.borrow().controller.document().entities[&id].placement;
    assert!((transform.0[2][1] - 1.).abs() < 1e-8, "local Y rotated toward local Z");
    assert!((transform.0[1][3] - 1.).abs() < 3e-6);
    assert!((transform.0[0][3] + 0.5).abs() < 3e-6);
    app.borrow_mut().controller.undo().unwrap();
}

#[test]
#[cfg(feature = "test-fixtures")]
fn positioner_viewport_handles_update_the_group_and_shift_snaps() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::gem::{GemRecord, GemSpec};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut document = Document::with_template_tolerance("positioner handles");
    let mut ids = Vec::new();
    for x in [-2., 2.] {
        let mut gem = GemRecord::new(GemSpec::round(3., 1.95).unwrap()).entity(None).unwrap();
        gem.placement = lamynus_core::geometry::Transform::translation([x, 0., 0.]);
        ids.push(gem.id);
        document.entities.insert(gem.id, gem);
    }
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&ids).unwrap();
    app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    let app = std::cell::RefCell::new(app);
    let view_id = ViewId::LookingDown;
    let view = app.borrow().controller.workspace.views[&view_id].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let context = egui::Context::default();
    let frame = |mut events: Vec<egui::Event>, modifiers| {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let input = egui::RawInput { screen_rect: Some(rect), events, ..Default::default() };
        let mut output = context.run_ui(input, |ui| app.borrow_mut().test_gem_positioner_handles_ui(ui, view_id, &view, viewport, rect));
        output.textures_delta.clear();
    };
    let plain = egui::Modifiers::NONE;
    let shift = egui::Modifiers { shift: true, ..plain };
    let button = |pos, pressed, modifiers| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers };
    frame(vec![], plain);
    let handle = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "PositionerMoveX")))).unwrap().center();
    let p0 = view.camera.project([0., 0., 0.], viewport).unwrap().unwrap().screen;
    let p1 = view.camera.project([1., 0., 0.], viewport).unwrap().unwrap().screen;
    let delta = egui::vec2((p1[0] - p0[0]) as f32, (p1[1] - p0[1]) as f32) * 0.26;
    frame(vec![egui::Event::PointerMoved(handle), button(handle, true, shift)], shift);
    frame(vec![egui::Event::PointerMoved(handle + delta)], shift);
    frame(vec![button(handle + delta, false, shift)], shift);
    let moved = app.borrow().controller.gem_session().unwrap().moved;
    assert!((moved[0] - 0.3).abs() < 1e-8 && moved[1].abs() < 1e-8);
    frame(vec![], plain);
    let scale_handle = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-linear-rect", view_id as u8, "PositionerScale")))).unwrap().center();
    let q0 = view.camera.project([0.3, 0., 0.], viewport).unwrap().unwrap().screen;
    let q1 = view.camera.project([0.3 + std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.], viewport).unwrap().unwrap().screen;
    let scale_delta = egui::vec2((q1[0] - q0[0]) as f32, (q1[1] - q0[1]) as f32) * 0.6;
    frame(vec![egui::Event::PointerMoved(scale_handle), button(scale_handle, true, plain)], plain);
    frame(vec![egui::Event::PointerMoved(scale_handle + scale_delta)], plain);
    frame(vec![button(scale_handle + scale_delta, false, plain)], plain);
    assert!(app.borrow().controller.gem_session().unwrap().scale > 1.1);
    app.borrow_mut().controller.submit("Rotate=0,0,2").unwrap();
    frame(vec![], plain);
    let rotate_handle = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("gem-count-angle-rect", view_id as u8, "PositionerRotateZ")))).unwrap().center();
    let center = egui::pos2(q0[0] as f32, q0[1] as f32);
    let v = rotate_handle - center;
    let (sin, cos) = 0.3_f32.sin_cos();
    let rotated = center + egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
    frame(vec![egui::Event::PointerMoved(rotate_handle), button(rotate_handle, true, shift)], shift);
    frame(vec![egui::Event::PointerMoved(rotated)], shift);
    frame(vec![button(rotated, false, shift)], shift);
    let (angle, scale) = {
        let state = app.borrow();
        let session = state.controller.gem_session().unwrap();
        (session.rotation_deg[2], session.scale)
    };
    let steps = (angle - 2.) / 5.;
    assert!(steps.abs() >= 1. && (steps - steps.round()).abs() < 1e-8);
    app.borrow_mut().controller.submit("").unwrap();
    let (sin, cos) = angle.to_radians().sin_cos();
    for (id, x) in ids.iter().copied().zip([-2., 2.]) {
        let point = app.borrow().controller.document().entities[&id].placement.point([0.; 3]).unwrap();
        assert!((point[0] - (0.3 + x * scale * cos)).abs() < 1e-8);
        assert!((point[1] - x * scale * sin).abs() < 1e-8);
    }
    app.borrow_mut().controller.undo().unwrap();
    app.borrow_mut().controller.select_objects(&ids).unwrap();
    app.borrow_mut().controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    frame(vec![], plain);
    let plus = context.data(|data| data.get_temp::<egui::Rect>(egui::Id::new(("positioner-add-rect", view_id as u8)))).unwrap().center();
    frame(vec![egui::Event::PointerMoved(plus), button(plus, true, plain)], plain);
    frame(vec![button(plus, false, plain)], plain);
    assert_eq!(app.borrow().controller.gem_session().unwrap().positioner_snapshots.len(), 1);
    assert_eq!(app.borrow().controller.document().entities.len(), 2);
    app.borrow_mut().controller.submit("Cancel").unwrap();
}

#[test]
#[cfg(feature = "test-fixtures")]
fn positioner_many_copy_previews_are_bounded_and_keep_all_staged_copies() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::gem::{GemRecord, GemSpec};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let gem = GemRecord::new(GemSpec::round(4., 2.6).unwrap()).entity(None).unwrap();
    let id = gem.id;
    let mut document = Document::with_template_tolerance("many positioner previews");
    document.entities.insert(id, gem);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for _ in 0..200 { app.controller.gem_positioner_add_copy().unwrap(); }
    let context = egui::Context::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_preview_ui(ui, &view, viewport, rect));
    let lines = output.shapes.iter().filter(|item| matches!(item.shape, egui::Shape::LineSegment { .. })).count();
    let dots = output.shapes.iter().filter(|item| matches!(item.shape, egui::Shape::Circle(_))).count();
    output.textures_delta.clear();
    assert!(lines <= 42_768, "detailed preview edges remain bounded: {lines}");
    assert!(dots > 0, "additional copies are represented by points");
    assert_eq!(app.controller.gem_session().unwrap().positioner_snapshots.len(), 200);
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
#[cfg(feature = "test-fixtures")]
fn positioner_group_preview_draws_each_transformed_source() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::{gem::{GemRecord, GemSpec}, geometry::Mesh};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut document = Document::with_template_tolerance("positioner group preview");
    let mut ids = Vec::new();
    for x in [-2., 2.] {
        let mut gem = GemRecord::new(GemSpec::round(4., 2.6).unwrap()).entity(None).unwrap();
        gem.geometry = Geometry::Mesh(Mesh {
            vertices: vec![[-2., -2., 0.], [2., -2., 0.], [0., 2., 0.], [0., 0., 2.]],
            faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
            normals: vec![], colors: vec![], corner_uvs: vec![],
        });
        gem.placement = lamynus_core::geometry::Transform::translation([x, 0., 0.]);
        ids.push(gem.id);
        document.entities.insert(gem.id, gem);
    }
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&ids).unwrap();
    app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Move=5,0,0", "Rotate=0,0,90", "Scale=2"] { app.controller.submit(option).unwrap(); }
    let context = egui::Context::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_preview_ui(ui, &view, viewport, rect));
    let count = output.shapes.iter().filter(|shape| matches!(shape.shape, egui::Shape::LineSegment { .. })).count();
    let projected = view.camera.project([9., -8., 0.], viewport).unwrap().unwrap().screen;
    let expected = egui::pos2(projected[0] as f32, projected[1] as f32);
    let found = output.shapes.iter().any(|shape| match &shape.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
        _ => false,
    });
    output.textures_delta.clear();
    assert_eq!(count, 24);
    assert!(found, "group preview applies the common move, rotation and scale");
    app.controller.submit("+").unwrap();
    app.controller.submit("Move=7,0,0").unwrap();
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_preview_ui(ui, &view, viewport, rect));
    let count = output.shapes.iter().filter(|shape| matches!(shape.shape, egui::Shape::LineSegment { .. })).count();
    let projected = view.camera.project([11., -8., 0.], viewport).unwrap().unwrap().screen;
    let moved = egui::pos2(projected[0] as f32, projected[1] as f32);
    let has_point = |expected: egui::Pos2| output.shapes.iter().any(|shape| match &shape.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
        _ => false,
    });
    let (has_original, has_moved) = (has_point(expected), has_point(moved));
    output.textures_delta.clear();
    assert_eq!(count, 48);
    assert!(has_original && has_moved, "frozen and active copies both retain their preview placements");
}

#[test]
#[cfg(feature = "test-fixtures")]
fn positioner_duplicate_preview_draws_actual_source_geometry() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_core::{gem::{GemRecord, GemSpec}, geometry::Mesh};
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    let mut entity = GemRecord::new(GemSpec::round(4., 2.6).unwrap()).entity(None).unwrap();
    entity.geometry = Geometry::Mesh(Mesh {
        vertices: vec![[-2., -2., 0.], [2., -2., 0.], [0., 2., 0.], [0., 0., 2.]],
        faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![2, 0, 3]],
        normals: vec![], colors: vec![], corner_uvs: vec![],
    });
    let id = entity.id;
    let mut document = Document::with_template_tolerance("positioner source preview");
    document.entities.insert(id, entity);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(POSITIONER, InvocationOrigin::Cmd).unwrap();
    for option in ["Duplicate=Yes", "Move=1,0,0", "Scale=1.5"] { app.controller.submit(option).unwrap(); }
    let context = egui::Context::default();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let view = app.controller.workspace.views[&ViewId::LookingDown].clone();
    let viewport = Viewport { origin: [0., 0.], size: [800., 600.] };
    let mut output = context.run_ui(egui::RawInput { screen_rect: Some(rect), ..Default::default() },
        |ui| app.test_gem_preview_ui(ui, &view, viewport, rect));
    let count = output.shapes.iter().filter(|shape| matches!(shape.shape, egui::Shape::LineSegment { .. })).count();
    let screen = view.camera.project([-2., -3., 0.], viewport).unwrap().unwrap().screen;
    let expected = egui::pos2(screen[0] as f32, screen[1] as f32);
    let transformed_vertex_visible = output.shapes.iter().any(|shape| match &shape.shape {
        egui::Shape::LineSegment { points, .. } => points.iter().any(|point| point.distance(expected) < 0.01),
        _ => false,
    });
    output.textures_delta.clear();
    assert_eq!(count, 12, "the four tetrahedron faces are shown, not a generated round gem");
    assert!(transformed_vertex_visible, "source vertex should reflect the move and scale");
    assert_eq!(app.controller.document().entities.len(), 1);
}

#[test]
fn the_positioner_refuses_a_non_gem() {
    let mut controller = controller();
    controller
        .dispatch(lamynus_app::session::LINE, InvocationOrigin::Cmd)
        .expect("line");
    controller.accept_world_point([0.0, 0.0, 0.0]).expect("a");
    controller.accept_world_point([5.0, 0.0, 0.0]).expect("b");
    let id = last_entity(&controller);
    controller.select_objects(&[id]).expect("select");
    let error = controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect_err("not a gem");
    assert_eq!(
        error,
        lamynus_core::Error::Invalid("gem positioner needs one gem")
    );
}

#[test]
fn the_property_editor_is_one_transaction_and_undo_restores_every_field() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let original_girdle = gem_record(&controller.document().entities[&id])
        .unwrap()
        .spec
        .girdle_mm;
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(PROPERTIES, InvocationOrigin::Cmd)
        .expect("editor");
    {
        let editor = controller.gem_editor_mut().expect("editor");
        editor.label = "Centre stone".to_owned();
        editor.material = "ruby".to_owned();
        editor.color = [190, 30, 45, 255];
        editor.girdle_mm = 0.2;
    }
    let journal = controller.coordinator().undo_len();
    controller.gem_properties_apply().expect("apply");
    assert_eq!(controller.coordinator().undo_len(), journal + 1);
    let entity = &controller.document().entities[&id];
    assert_eq!(entity.label, "Centre stone");
    assert_eq!(entity.attributes.color, Some([190, 30, 45, 255]));
    let record = gem_record(entity).unwrap();
    assert_eq!(record.material, "ruby");
    assert!((record.spec.girdle_mm - 0.2).abs() < 1.0e-9);

    controller.undo().expect("undo");
    let entity = &controller.document().entities[&id];
    let record = gem_record(entity).unwrap();
    assert_ne!(entity.label, "Centre stone");
    assert_eq!(record.material, "diamond");
    assert!((record.spec.girdle_mm - original_girdle).abs() < 1.0e-9);
}

#[test]
fn the_property_editor_refuses_a_shared_instance() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect("positioner");
    controller.submit("Duplicate=Yes").expect("duplicate");
    controller.submit("").expect("apply");
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(PROPERTIES, InvocationOrigin::Cmd)
        .expect("editor");
    assert_eq!(controller.gem_editor().unwrap().shared, 2);
    controller.gem_editor_mut().unwrap().length_mm = 8.0;
    assert_eq!(
        controller.gem_properties_apply().expect_err("shared"),
        lamynus_core::Error::Invalid("shared gem definition")
    );
    controller.gem_properties_close();
}

#[test]
fn a_property_edit_never_recolours_the_rest_of_the_scene() {
    let mut controller = controller();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("first");
    controller.submit("").expect("apply");
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("second");
    controller.submit("").expect("apply");
    let ids: Vec<ObjectId> = controller
        .document()
        .entities
        .values()
        .filter(|entity| gem_record(entity).is_some())
        .map(|entity| entity.id)
        .collect();
    assert_eq!(ids.len(), 2);
    controller.select_objects(&[ids[0]]).expect("select");
    controller
        .dispatch(PROPERTIES, InvocationOrigin::Cmd)
        .expect("editor");
    controller.gem_editor_mut().unwrap().color = [10, 200, 10, 255];
    controller.gem_properties_apply().expect("apply");
    assert_eq!(
        controller.document().entities[&ids[0]].attributes.color,
        Some([10, 200, 10, 255])
    );
    assert_ne!(
        controller.document().entities[&ids[1]].attributes.color,
        Some([10, 200, 10, 255]),
        "the other gem keeps its own colour"
    );
}

#[test]
fn the_f6_gem_context_enables_properties_but_not_the_unimplemented_report() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let document = controller.document().clone();
    let selection: BTreeSet<ObjectId> = [id].into_iter().collect();
    let context = f6::context(
        &document,
        &selection,
        Providers {
            m05_gem: true,
            ..Providers::default()
        },
    );
    assert_eq!(context.kind, f6::ContextKind::Gem);
    let properties = context
        .actions
        .iter()
        .find(|action| action.id == PROPERTIES)
        .expect("gem properties action");
    assert!(properties.availability.enabled());
    let report = context
        .actions
        .iter()
        .find(|action| action.id == "GemReport")
        .expect("gem report action");
    assert!(!report.availability.enabled(), "L2-04-13 owns the report");
    controller.gem_cancel();
}

#[test]
fn the_typed_command_names_start_the_same_services() {
    let mut controller = controller();
    for (text, tool) in [
        ("gvLoader", "LAMYNUS-GEM-001"),
        ("gvEmerald", "LAMYNUS-GEM-013"),
        ("gvBaguette", "LAMYNUS-GEM-014"),
    ] {
        controller.submit(text).expect("command");
        assert_eq!(controller.gem_session().unwrap().tool.command(), tool);
        controller.submit("Cancel").expect("cancel");
    }
    controller
        .submit("gvGemPositioner")
        .expect("positioner opens waiting for a gem pick");
    assert_eq!(
        controller.gem_needs_viewport_pick(),
        Some(lamynus_app::session::gem::GemTool::Positioner)
    );
    assert!(
        controller.submit("").is_err(),
        "apply without a picked gem is refused"
    );
    controller.submit("Cancel").expect("cancel");
    // The palette names resolve to the same owner even without a selection.
    assert!(lamynus_app::session::gem::handles("BuilderCustomGem"));
    assert!(lamynus_app::session::gem::handles("BuilderGemLoader"));
    assert!(lamynus_app::session::gem::handles("BuilderGemPositioner"));
}

#[test]
fn a_gem_mutation_is_the_only_way_the_tools_touch_the_document() {
    // The positioner composes a placement mutation; a gem insert is an insert. Nothing here
    // writes directly to the document, which is what makes one Undo enough.
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect("positioner");
    controller.submit("Move=1,2,3").expect("move");
    let before = controller.document().revision;
    controller.gem_apply().expect("apply");
    assert_eq!(controller.document().revision, before + 1);
}

#[test]
fn the_loader_preview_is_world_space_and_never_committed() {
    let mut controller = controller();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("Size=6.5").expect("size");
    let preview = controller.gem_world_preview().expect("preview");
    assert!(preview.mesh.closed);
    assert!((preview.mesh.extents_mm[0] - 6.5).abs() < 1.0e-9);
    assert_eq!(preview.placement.point([0.0; 3]).unwrap(), [0.0; 3]);
    assert!(controller.document().entities.is_empty());

    controller.submit("Origin=1,2,3").expect("origin");
    let moved = controller.gem_world_preview().expect("moved preview");
    assert_eq!(moved.placement.point([0.0; 3]).unwrap(), [1.0, 2.0, 3.0]);
    assert!(
        controller.document().entities.is_empty(),
        "preview stays false"
    );

    controller.submit("").expect("apply");
    let id = last_entity(&controller);
    let committed = controller.document().entities[&id].placement;
    assert_eq!(committed.point([0.0; 3]).unwrap(), [1.0, 2.0, 3.0]);
}

#[test]
fn the_positioner_preview_mirrors_move_rotate_and_scale() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(POSITIONER, InvocationOrigin::Cmd)
        .expect("positioner");
    controller.submit("Move=2,0,0").expect("move");
    controller.submit("Rotate=0,0,90").expect("rotate");
    controller.submit("Scale=1.1").expect("scale");
    let preview = controller.gem_world_preview().expect("preview");
    assert!((preview.mesh.extents_mm[0] - 6.5 * 1.1).abs() < 1.0e-6);
    controller.gem_apply().expect("apply");
    let entity = &controller.document().entities[&id];
    assert_eq!(preview.placement, entity.placement);
}

#[cfg(feature = "occt-brep")]
#[test]
fn the_loader_commits_an_editable_brep_with_the_mesh_volume() {
    let mut controller = controller();
    let id = add_round_gem(&mut controller);
    let limits = Limits::default();
    let entity = &controller.document().entities[&id];
    let Geometry::Brep(brep) = &entity.geometry else {
        panic!("the kernel build commits a B-Rep gem body");
    };
    brep.validate(&limits).expect("admitted B-Rep");
    let volume = lamynus_kernel::brep::source_volume(brep, &limits).expect("source volume");
    let record = gem_record_in(controller.document(), id).expect("record");
    let mesh = build_mesh(&record.spec).expect("mesh");
    assert!((volume - mesh.volume_mm3).abs() / mesh.volume_mm3 < 1.0e-6);

    // Editing the gem keeps the body kind: the property editor re-sews instead of downgrading.
    controller.select_objects(&[id]).expect("select");
    controller
        .dispatch(PROPERTIES, InvocationOrigin::Cmd)
        .expect("editor");
    controller.gem_editor_mut().expect("editor").girdle_mm = 0.2;
    controller.gem_properties_apply().expect("apply");
    assert!(matches!(
        controller.document().entities[&id].geometry,
        Geometry::Brep(_)
    ));
}

#[cfg(feature = "occt-brep")]
#[test]
fn the_brep_option_keeps_the_portable_mesh_body() {
    let mut controller = controller();
    controller
        .dispatch(LOADER, InvocationOrigin::Cmd)
        .expect("loader");
    controller.submit("BRep=No").expect("mesh opt-out");
    controller.submit("").expect("apply");
    let id = last_entity(&controller);
    assert!(matches!(
        controller.document().entities[&id].geometry,
        Geometry::Mesh(_)
    ));
}

#[test]
fn dust_marquire_previews_and_reopens_with_its_named_shape_and_dimensions() {
    for (origin, option) in [
        (InvocationOrigin::Menu, "Shape=Dust Marquire"),
        (InvocationOrigin::Cmd, "Cut=dust-marquire"),
    ] {
        let mut controller = controller();
        controller.dispatch(LOADER, origin).unwrap();
        controller.submit(option).unwrap();
        let session = controller.gem_session().unwrap();
        assert_eq!(session.shape, GemShape::DustMarquire);
        assert_eq!(session.cut, GemCut::Diamond);
        assert_eq!(session.dimensions, [11.52, 6.04643, 3.93127]);
        assert!(session.preview().unwrap().closed);
        assert!(controller.document().entities.is_empty());
        assert!(controller.submit("BRep=Yes").is_err());
        controller.submit("").unwrap();
        let id = only_gem(&controller);
        let spec = gem_record_in(controller.document(), id).unwrap().spec;
        assert!((spec.girdle_mm - 0.20914).abs() < 1e-9);
        assert!(matches!(controller.document().entities[&id].geometry, Geometry::Mesh(_)));
        controller.undo().unwrap();
        assert!(controller.document().entities.is_empty());
        controller.redo().unwrap();
        let path = std::env::temp_dir().join(format!("lamynus-dust-marquire-{id}.lamx"));
        controller.save_archive_for_batch(&path).unwrap();
        let reopened = Controller::from_file(&path, Limits::default());
        std::fs::remove_file(&path).unwrap();
        assert_eq!(gem_record_in(reopened.unwrap().document(), id).unwrap().spec, spec);
    }
}

#[test]
fn loader_routes_pearl_to_the_same_preview_and_commit() {
    let mut controller = controller();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("Cut=Pearl").unwrap();
    controller.submit("Size=6.2").unwrap();
    controller.submit("BRep=No").unwrap();
    let session = controller.gem_session().unwrap();
    assert_eq!(session.cut, GemCut::Pearl);
    assert_eq!(session.preview().unwrap().extents_mm, [6.2; 3]);
    controller.submit("").unwrap();
    let gem = gem_record_in(controller.document(), only_gem(&controller)).unwrap();
    assert_eq!(gem.spec.cut, GemCut::Pearl);
    assert_eq!(gem.spec.depth_mm(), 6.2);
}

#[cfg(feature = "occt-brep")]
#[test]
fn loader_inserts_two_independent_brep_bodies_in_one_undo_step() {
    let mut controller = controller();
    controller.dispatch(LOADER, InvocationOrigin::Cmd).unwrap();
    controller.submit("0,0,0").unwrap();
    controller.submit("10,0,0").unwrap();
    controller.submit("").unwrap();
    let entities = &controller.document().entities;
    assert_eq!(entities.len(), 2);
    assert!(entities.values().all(|entity| matches!(entity.geometry, Geometry::Brep(_))));
    let ids: Vec<_> = entities.keys()
        .map(|id| gem_record_in(controller.document(), *id).unwrap().gem_id)
        .collect();
    assert_ne!(ids[0], ids[1]);
    controller.undo().unwrap();
    assert!(controller.document().entities.is_empty());
    controller.redo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);
}

#[test]
fn custom_gem_and_positioner_open_without_selection_and_accept_pick() {
    use lamynus_app::session::gem::{CUSTOM, GemTool};
    let mut controller = controller();
    let gem = add_round_gem(&mut controller);
    controller.submit("Circle").unwrap();
    controller.accept_world_point([0.0, 0.0, 0.0]).unwrap();
    controller.accept_world_point([4.0, 0.0, 0.0]).unwrap();
    let curve_id = *controller
        .document()
        .entities
        .iter()
        .find_map(|(id, entity)| {
            matches!(entity.geometry, lamynus_core::geometry::Geometry::Curve(_)).then_some(id)
        })
        .expect("circle curve");
    controller.clear_selection();

    controller.dispatch(CUSTOM, InvocationOrigin::Menu).unwrap();
    assert_eq!(controller.gem_needs_viewport_pick(), Some(GemTool::Custom));
    assert!(controller.gem_prompt().unwrap().contains("select a closed planar curve"));
    controller.gem_custom_pick_curve(curve_id).unwrap();
    assert_eq!(controller.gem_needs_viewport_pick(), None);
    controller.gem_apply().unwrap();
    assert_eq!(controller.document().entities.len(), 3);
    controller.undo().unwrap();
    assert_eq!(controller.document().entities.len(), 2);

    controller.clear_selection();
    controller.submit("MSR").unwrap();
    assert_eq!(controller.gem_needs_viewport_pick(), Some(GemTool::Positioner));
    assert!(controller.gem_prompt().unwrap().contains("select a gem"));
    controller.gem_positioner_pick_gem(gem).unwrap();
    assert_eq!(controller.gem_needs_viewport_pick(), None);
    controller.submit("Move=3,0,0").unwrap();
    controller.submit("").unwrap();
    let moved = controller.document().entities[&gem]
        .placement
        .point([0.0, 0.0, 0.0])
        .unwrap();
    assert!((moved[0] - 3.0).abs() < 1e-6);
    controller.undo().unwrap();
}

#[test]
fn f6_gem_guides_presets_and_gem_edits_prompts_work() {
    use lamynus_app::session::context_presets::ContextPreset;
    let mut controller = controller();
    let gem = add_round_gem(&mut controller);
    controller.select_objects(&[gem]).unwrap();

    for script in [
        "_gvGemGuides GobalToggle",
        "_gvGemGuides _Information=_On _Enter",
        "_gvGemGuides _Reset _Enter",
    ] {
        let preset = ContextPreset::parse(script).expect(script);
        assert!(preset.disabled_reason(&controller).is_none());
        preset.start(&mut controller, script, InvocationOrigin::F6).unwrap();
        assert!(!controller.is_running());
    }

    controller.dispatch("BuilderGemControl", InvocationOrigin::Menu).unwrap();
    let control_prompt = controller.gem_edits_prompt().unwrap();
    assert!(control_prompt.contains("1 gem(s) selected"), "got {control_prompt}");
    controller.gem_edits_cancel();

    controller.dispatch("OthersLoadStyle", InvocationOrigin::Menu).unwrap();
    let load_prompt = controller.gem_edits_prompt().unwrap();
    assert!(load_prompt.contains("1 gem(s) selected"), "got {load_prompt}");
    controller.gem_edits_cancel();
}

#[test]
fn pave_sphere_accepts_x4_t0_gem_size_and_pattern_b() {
    let mut controller = controller();
    controller.dispatch("BuilderPaveSphere", InvocationOrigin::Menu).unwrap();
    controller.submit("Count=0").unwrap();
    controller.submit("X=4").unwrap();
    controller.submit("T=0").unwrap();
    controller.submit("Size=2.0").unwrap();
    controller.submit("Removal=B").unwrap();
    let session = controller.gem_pave_session().unwrap();
    assert!(session.preview_count() > 0);
    controller.gem_pave_apply().unwrap();
    assert!(!controller.document().entities.is_empty());
    controller.undo().unwrap();
    assert!(controller.document().entities.is_empty());
}

#[test]
fn baguette_taper_and_emerald_move_rotate_commit_properly() {
    use lamynus_core::gem::gem_record_in;
    let mut controller = controller();
    controller.submit("gvBaguette").unwrap();
    controller.submit("Length=8").unwrap();
    controller.submit("WidthBottom=4").unwrap();
    controller.submit("WidthTop=2").unwrap();
    controller.submit("Move=5,-2,1").unwrap();
    controller.submit("Rotate=0,0,90").unwrap();
    let preview = controller.gem_world_preview().unwrap();
    let preview_center = preview.placement.point([0.0, 0.0, 0.0]).unwrap();
    assert!((preview_center[0] - 5.0).abs() < 1e-6);
    assert!((preview_center[1] + 2.0).abs() < 1e-6);
    assert!((preview_center[2] - 1.0).abs() < 1e-6);
    controller.submit("").unwrap();
    let bag_id = last_entity(&controller);
    let bag_entity = &controller.document().entities[&bag_id];
    let bag_center = bag_entity.placement.point([0.0, 0.0, 0.0]).unwrap();
    assert!((bag_center[0] - 5.0).abs() < 1e-6);
    assert!((bag_center[1] + 2.0).abs() < 1e-6);
    assert!((bag_center[2] - 1.0).abs() < 1e-6);
    // 90 deg rotation about Z maps local +X to world +Y.
    let x_dir = bag_entity.placement.point([1.0, 0.0, 0.0]).unwrap();
    assert!((x_dir[0] - 5.0).abs() < 1e-6);
    assert!((x_dir[1] - (-1.0)).abs() < 1e-6);
    let record = gem_record_in(controller.document(), bag_id).unwrap();
    assert_eq!(record.spec.shape, lamynus_core::gem::GemShape::Baguette);
    let profile = record.spec.profile.as_ref().expect("tapered trapezoid profile");
    assert_eq!(profile.len(), 4);
    assert!((profile[0][1] - 1.0).abs() < 1e-6, "top half-width 1.0 mm");
    assert!((profile[1][1] - 2.0).abs() < 1e-6, "bottom half-width 2.0 mm");

    // Emerald Move + Rotate + Reset
    controller.submit("gvEmerald").unwrap();
    controller.submit("Move=3,4,5").unwrap();
    controller.submit("Rotate=15,0,0").unwrap();
    controller.submit("Reset").unwrap();
    let session = controller.gem_session().unwrap();
    assert_eq!(session.moved, [0.0, 0.0, 0.0]);
    assert_eq!(session.rotation_deg, [0.0, 0.0, 0.0]);
    controller.submit("Move=2,3,4").unwrap();
    controller.submit("").unwrap();
    let em_id = *controller
        .document()
        .entities
        .keys()
        .find(|id| **id != bag_id)
        .unwrap();
    let em_center = controller.document().entities[&em_id]
        .placement
        .point([0.0, 0.0, 0.0])
        .unwrap();
    assert!((em_center[0] - 2.0).abs() < 1e-6);
    assert!((em_center[1] - 3.0).abs() < 1e-6);
    assert!((em_center[2] - 4.0).abs() < 1e-6);
}

#[cfg(feature = "test-fixtures")]
#[test]
fn emerald_corner_and_builder_girdles_drag_the_preview_and_commit_mm() {
    use eframe::egui;
    use lamynus_app::ui::MatrixApp;
    use lamynus_scene::{camera::Viewport, workspace::ViewId};
    for tool in [EMERALD, BAGUETTE] {
        let mut app = MatrixApp::new(Document::with_template_tolerance("builder gestures")).unwrap();
        app.controller.dispatch(tool, InvocationOrigin::Menu).unwrap();
        for option in ["Length=10", "Width=6", "Depth=4", "Girdle=0.4", "BRep=Off"] {
            app.controller.submit(option).unwrap();
        }
        let ctx = egui::Context::default();
        let frame = |app: &mut MatrixApp, events| {
            let mut out = ctx.run_ui(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 800.))),
                focused: true, events, ..Default::default()
            }, |ui| app.show(ui));
            out.textures_delta.clear();
        };
        for _ in 0..10 { frame(&mut app, vec![]); }
        for (key, view_id, axis, gain) in [
            ("Corner", ViewId::LookingDown, [-0.5, -0.5, 0.], 1.0),
            ("Girdle", ViewId::ThroughFinger, [0., 0., 0.5], 1.0),
        ] {
            if key == "Corner" && tool == BAGUETTE { continue; }
            let handle = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(
                ("gem-count-linear-rect", view_id as u8, key)))).expect("visible builder control").center();
            let rect = app.view_rects[&view_id];
            let viewport = Viewport { origin: [rect.min.x.into(), rect.min.y.into()], size: [rect.width().into(), rect.height().into()] };
            let camera = &app.controller.workspace.views[&view_id].camera;
            let project = |point| {
                let s = camera.project(point, viewport).unwrap().unwrap().screen;
                egui::pos2(s[0] as f32, s[1] as f32)
            };
            let target = handle + (project(axis) - project([0.; 3]));
            let read = |app: &MatrixApp| {
                let spec = app.controller.gem_session().unwrap().spec().unwrap();
                if key == "Corner" { spec.corner_mm } else { spec.girdle_mm }
            };
            let before = read(&app);
            let button = |pos, pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            frame(&mut app, vec![egui::Event::PointerMoved(handle)]);
            frame(&mut app, vec![button(handle, true)]);
            frame(&mut app, vec![egui::Event::PointerMoved(target)]);
            frame(&mut app, vec![button(target, false)]);
            assert!((read(&app) - before - gain).abs() < 0.02, "{tool}: {key} started at {before}, now {}", read(&app));
            assert!(app.controller.document().entities.is_empty());
        }
        let expected = app.controller.gem_session().unwrap().spec().unwrap();
        app.controller.submit("").unwrap();
        let id = only_gem(&app.controller);
        assert_eq!(gem_record_in(app.controller.document(), id).unwrap().spec, expected);
        app.controller.undo().unwrap();
        assert!(app.controller.document().entities.is_empty());
    }
}
