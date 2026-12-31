// SPDX-License-Identifier: LGPL-2.1-or-later
//! A selected Box must delete in one transaction, both through the controller and after a
//! viewport click plus the Delete key.
use lamynus_app::session::Controller;
use lamynus_app::ui_replay;
use lamynus_core::budget::Limits;
use lamynus_core::model::Document;
use serde_json::json;

fn box_controller() -> Controller {
    let mut controller = Controller::new(Document::new("box delete"), Limits::default()).unwrap();
    controller.submit("Box").unwrap();
    controller.submit("0,0,0").unwrap();
    controller.submit("10,20,0").unwrap();
    controller.submit("30").unwrap();
    assert_eq!(controller.document().entities.len(), 1, "box committed");
    controller
}

#[test]
fn a_selected_box_deletes_through_the_controller() {
    let mut controller = box_controller();
    let id = *controller.document().entities.keys().next().unwrap();
    controller.select_objects(&[id]).expect("box selection");
    assert_eq!(controller.delete_objects(&[id]).unwrap(), 1);
    assert!(controller.document().entities.is_empty());
}

#[test]
fn a_box_selected_by_click_then_delete_leaves_an_empty_document() {
    let mut app = lamynus_app::ui::MatrixApp::from_controller(box_controller()).unwrap();
    let probe = ui_replay::replay_app(&mut app, [1280., 800.], 1.0, &[json!({"wait":1})]).unwrap();
    let rect = probe["steps"][0]["views"].as_array().unwrap().iter().find(|v| v["view"]=="Perspective").unwrap()["rect"].as_array().unwrap();
    let viewport = lamynus_scene::camera::Viewport {
        origin: [rect[0].as_f64().unwrap(), rect[1].as_f64().unwrap()],
        size: [rect[2].as_f64().unwrap(), rect[3].as_f64().unwrap()],
    };
    let centre = app.controller.workspace.views[&lamynus_scene::workspace::ViewId::Perspective]
        .camera.project([5., 10., 15.], viewport).unwrap().unwrap().screen;
    let undo = app.controller.coordinator().undo_len();
    let result = ui_replay::replay_app(&mut app, [1280., 800.], 1.0, &[json!({"click": centre}), json!({"key":"Delete"})]).unwrap();
    assert_eq!(result["steps"][1]["selection"].as_array().unwrap().len(), 1);
    let step = &result["steps"][2];
    assert_eq!(step["objects"], 0, "Delete must remove the selected box: {step}");
    assert_eq!(step["undo"], undo + 1, "one Delete transaction: {step}");
}