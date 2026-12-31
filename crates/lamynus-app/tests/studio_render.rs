// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_app::session::{Controller, InvocationOrigin};
use lamynus_core::{
    budget::Limits,
    geometry::{Geometry, Mesh},
    model::{Document, Entity},
};

#[test]
fn studio_dispatch_requires_inputs_and_saves_real_pixels_without_editing_the_model() {
    let mut doc = Document::with_template_tolerance("Studio");
    let e = Entity::new(
        "stone",
        Geometry::Mesh(Mesh {
            vertices: vec![[0., 0., 0.], [2., 0., 0.], [0., 2., 0.], [0., 0., 2.]],
            faces: vec![vec![0, 2, 1], vec![0, 1, 3], vec![0, 3, 2], vec![1, 2, 3]],
            normals: vec![],
            colors: vec![],
            corner_uvs: vec![],
        }),
        None,
    );
    doc.entities.insert(e.id, e);
    let mut c = Controller::new(doc, Limits::default()).unwrap();
    let revision = c.document().revision;
    let dir = std::env::temp_dir().join(format!("lamynus-studio-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("four views.png");
    let second = dir.join("copy.png");
    assert!(c.submit("RenderSetSpotLighttoView").is_err());
    assert!(c.submit("RenderSaveRenderWindowAs").is_err());
    for id in [
        "BuilderRenderEditor",
        "RenderSetRenderer",
        "RenderCreateSpotlight",
        "RenderSetSpotLighttoView",
        "RenderCreatePointLight",
        "RenderCreateLinearLight",
        "RenderCreateRectangularLight",
        "RenderCreateDirectionalLight",
        "BuilderFourViewCapture",
    ] {
        let target = c.icon_target(id, None).unwrap();
        assert!(target.enabled && !target.addon, "{id}");
        c.dispatch(&target.command, InvocationOrigin::Menu).unwrap();
    }
    c.submit(&format!("BuilderFourViewCapture \"{}\"", path.display()))
        .unwrap();
    assert!(c.submit(&format!("Render {}", path.display())).is_err());
    c.submit(&format!("SaveRenderWindowAs {}", second.display()))
        .unwrap();
    let image = image::open(&path).unwrap().to_rgb8();
    assert_eq!(image.dimensions(), (800, 800));
    assert!(image.pixels().any(|p| p != image.get_pixel(0, 0)));
    assert_eq!(image, image::open(&second).unwrap().to_rgb8());
    assert_eq!(c.document().revision, revision);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(second).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn alpha_erase_preserves_the_input_and_removes_or_flattens_transparency() {
    let mut c = Controller::new(
        Document::with_template_tolerance("Alpha"),
        Limits::default(),
    )
    .unwrap();
    let dir = std::env::temp_dir().join(format!("lamynus-alpha-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let input = dir.join("before.png");
    let output = dir.join("after.png");
    let flat = dir.join("flat.png");
    image::RgbaImage::from_pixel(2, 2, image::Rgba([4, 5, 6, 0]))
        .save(&input)
        .unwrap();
    let id = c.icon_target("gvAlphaErase", None).unwrap();
    assert!(id.enabled);
    c.dispatch(&id.command, InvocationOrigin::Menu).unwrap();
    let cmd = |p: &std::path::Path| format!("gvAlphaErase {} | {}", input.display(), p.display());
    c.submit(&cmd(&output)).unwrap();
    assert!(c.submit(&cmd(&output)).is_err());
    c.submit(&(cmd(&flat) + " | 114499")).unwrap();
    assert_eq!(
        image::open(&output).unwrap().into_rgb8().get_pixel(0, 0).0,
        [4, 5, 6]
    );
    assert_eq!(
        image::open(&flat).unwrap().into_rgb8().get_pixel(0, 0).0,
        [17, 68, 153]
    );
    assert!(image::open(&input).unwrap().color().has_alpha());
    assert!(!image::open(&flat).unwrap().color().has_alpha());
    for file in [input, output, flat] {
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
