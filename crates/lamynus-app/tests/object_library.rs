// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_app::object_library::{self, LibraryItem};
use lamynus_core::budget::Limits;

#[test]
fn library_lists_objects_and_rejects_stale_selection() {
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let root = Temp(std::env::temp_dir().join(format!("lamynus-object-library-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir_all(root.0.join("Categories")).unwrap();
    std::fs::write(root.0.join("Oval.3DM"), b"test data").unwrap();
    std::fs::write(root.0.join("Oval.bmp"), b"thumbnail").unwrap();
    std::fs::write(root.0.join("ignored.txt"), b"text").unwrap();
    std::fs::write(root.0.join("empty.3dm"), b"").unwrap();
    let items = object_library::list(&root.0, &Limits::default()).unwrap();
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[0], LibraryItem::Folder { name, .. } if name == "Categories"));
    assert!(matches!(&items[1], LibraryItem::Object { name, thumbnail: Some(_), .. } if name == "Oval"));
    items[1].check_fresh().unwrap();
    std::fs::write(root.0.join("Oval.3DM"), b"changed length").unwrap();
    assert!(items[1].check_fresh().is_err());
    let mut limits = Limits::default(); limits.max_nodes = 1;
    assert!(object_library::list(&root.0, &limits).is_err());
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn installed_matrix_links_are_visible_to_the_object_catalog() {
    let path = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\LinksEtc");
    let items = object_library::list(path, &Limits::default()).unwrap();
    let object = items.iter().find(|item| item.name() == "Box Link").unwrap();
    object.check_fresh().unwrap();
    assert!(items.iter().filter(|item| matches!(item, LibraryItem::Object { .. })).count() > 1);
}

#[test]
#[ignore = "requires native exchange, pinned workers and the local Matrix 9 sample"]
fn docked_browser_selects_and_applies_local_object() {
    use eframe::egui;
    use lamynus_app::{dock_layout::{DockSide, FloatRect, SectionId}, session::{InvocationOrigin, gem_placement::{ON_CURVE, CURVE_ROW_SLOT}}, tool_panel::ToolPanel, ui::MatrixApp};
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}};
    struct Temp(std::path::PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let root = Temp(std::env::temp_dir().join(format!("lamynus-browser-panel-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir(&root.0).unwrap();
    let source = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\LinksEtc\Box Link.3dm");
    let local = root.0.join("Box Link.3dm");
    std::fs::copy(source, &local).unwrap();
    let original = std::fs::read(&local).unwrap();
    let line = Entity::new("curve", Geometry::Curve(Curve::Line { start: [0., 0., 0.], end: [30., 0., 0.], domain: [0., 1.] }), None);
    let id = line.id;
    let mut document = Document::with_template_tolerance("browser panel import");
    document.entities.insert(id, line);
    let mut app = MatrixApp::new(document).unwrap();
    app.controller.select_objects(&[id]).unwrap();
    app.controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    app.controller.submit("Count=2").unwrap();
    let before = app.controller.document().entities.clone();
    let ctx = egui::Context::default();
    let frame = |app: &mut MatrixApp, events| ctx.run_ui(egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600., 1100.))),
        focused: true, events, ..Default::default()
    }, |ui| app.show(ui));
    let click = |app: &mut MatrixApp, pos| {
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let mut output = frame(app, vec![egui::Event::PointerMoved(pos), button(true)]); output.textures_delta.clear();
        let mut output = frame(app, vec![button(false)]); output.textures_delta.clear();
    };
    let find = |output: &egui::FullOutput, text: &str| output.shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Text(value) if value.galley.job.text.contains(text) && shape.clip_rect.contains(value.pos) => Some(value.pos + egui::vec2(8., 5.)),
        _ => None,
    });
    for _ in 0..16 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    assert!(app.float_menu_section(SectionId::Tool(ToolPanel::Placement(lamynus_app::session::gem_placement::GemPlacementTool::OnCurve)), FloatRect { x: 450., y: 40., width: 600., height: 1000. }));
    for _ in 0..8 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    let mut output = frame(&mut app, vec![]);
    let browser = find(&output, "Browser…").expect("Browser button visible"); output.textures_delta.clear();
    click(&mut app, browser);
    for _ in 0..8 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    assert!(app.section_rect(ToolPanel::ObjectBrowser.key()).is_some(), "Browser did not open after clicking {browser:?}");
    assert!(app.dock_menu_section(SectionId::Tool(ToolPanel::ObjectBrowser), DockSide::Right));
    assert!(app.float_menu_section(SectionId::Tool(ToolPanel::ObjectBrowser), FloatRect { x: 800., y: 80., width: 500., height: 850. }));
    for _ in 0..8 { let mut output = frame(&mut app, vec![]); output.textures_delta.clear(); }
    let mut output = frame(&mut app, vec![]);
    let path = find(&output, "Resources").expect("library path visible"); output.textures_delta.clear();
    click(&mut app, path);
    let modifiers = egui::Modifiers { ctrl: true, command: true, ..Default::default() };
    let events = vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers },
        egui::Event::Text(root.0.to_string_lossy().into_owned())];
    let mut output = frame(&mut app, events); output.textures_delta.clear();
    let mut output = frame(&mut app, vec![]); let open = find(&output, "Open folder").expect("open folder visible"); output.textures_delta.clear();
    click(&mut app, open);
    let mut output = frame(&mut app, vec![]); let object = find(&output, "Box Link").expect("Box Link visible"); output.textures_delta.clear();
    click(&mut app, object);
    assert_eq!(app.controller.document().entities, before, "preview must not modify the document");
    app.controller.submit("Count=18").unwrap();
    let mut output = frame(&mut app, vec![]);
    assert!(find(&output, "gem spacing smaller than gem size").is_some(), "the Browser must explain an oversized count");
    let disabled_apply = find(&output, "Apply to curve").expect("disabled apply visible");
    output.textures_delta.clear();
    click(&mut app, disabled_apply);
    assert_eq!(app.controller.document().entities, before);
    assert!(app.controller.gem_placement_session().is_some());
    let mut output = frame(&mut app, vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None,
        pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
    output.textures_delta.clear();
    assert_eq!(app.controller.document().entities, before, "Enter must not commit default gems while Browser is open");
    assert!(app.controller.gem_placement_session().is_some());
    app.controller.submit("Count=2").unwrap();
    let mut output = frame(&mut app, vec![]); let apply = find(&output, "Apply to curve").expect("apply visible"); output.textures_delta.clear();
    let mut changed = original.clone(); changed.push(0);
    std::fs::write(&local, changed).unwrap();
    click(&mut app, apply);
    assert_eq!(app.controller.document().entities, before, "changed library source must not be applied");
    assert!(app.status_line().contains("stale object library file"), "stale-source refusal must be reported: {}", app.status_line());
    std::fs::write(&local, &original).unwrap();
    let mut output = frame(&mut app, vec![]); let open = find(&output, "Open folder").expect("browser stays open"); output.textures_delta.clear();
    click(&mut app, open);
    let mut output = frame(&mut app, vec![]); let object = find(&output, "Box Link").expect("reloaded object visible"); output.textures_delta.clear();
    click(&mut app, object);
    let mut output = frame(&mut app, vec![]); find(&output, "Apply to curve").expect("apply visible after reload"); output.textures_delta.clear();
    let mut output = frame(&mut app, vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None,
        pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]); output.textures_delta.clear();
    assert!(app.controller.document().entities.values().any(|entity| entity.extension(CURVE_ROW_SLOT).is_some()), "Enter must create a linked object row");
    app.controller.undo().unwrap();
    assert_eq!(app.controller.document().entities, before);
}

#[test]
#[ignore = "requires native exchange and local Matrix 9 sample"]
fn browser_import_is_private_until_dropped() {
    use lamynus_core::{model::Document, transaction::{Cancellation, TransactionCoordinator, World}};
    use sha2::{Digest, Sha256};
    let exe = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/native-exchange/Release/lamynus-exchange-native.exe").canonicalize().unwrap();
    let digest: [u8;32] = Sha256::digest(std::fs::read(&exe).unwrap()).into();
    let host = lamynus_app::three_dm_host::ThreeDmHost::admit(&exe, digest).unwrap();
    let limits = Limits::default();
    let doc = Document::with_template_tolerance("browser staging");
    let document = doc.id;
    let mut coordinator = TransactionCoordinator::new(World::new(vec![doc], &limits).unwrap(), limits).unwrap();
    let before = coordinator.snapshot();
    let baseline = coordinator.external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache);
    let path = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\LinksEtc");
    let item = object_library::list(path, &limits).unwrap().into_iter().find(|x| x.name() == "Box Link").unwrap();
    let staged = object_library::stage_object(&item, &host, &coordinator, document, &Cancellation::default()).unwrap();
    assert!(!staged.roots().is_empty());
    assert!(staged.roots().iter().all(|id| staged.candidate_document().entities.contains_key(id)));
    assert!(staged.candidate_document().entities.len() > coordinator.world().documents[&document].entities.len());
    assert_eq!(coordinator.snapshot(), before);
    let preview = staged.into_preview(&coordinator).unwrap();
    assert!(preview.scene.objects.iter().any(|object| preview.staged.roots().contains(&object.root) && object.visible));
    assert!(preview.source_measured, "Box Link width must come from imported source geometry");
    let sampled_width = preview.width.expect("sample has measurable source width");
    assert!(sampled_width.is_finite() && sampled_width > 0.);
    let transform = lamynus_core::geometry::Transform::translation([12., 5., 2.]);
    let station = lamynus_core::gem_placement::GemStation {
        index: 0, fraction: 0., arc_length_mm: 0., point: [12.,5.,2.], tangent: [1.,0.,0.], axis: [0.,0.,1.],
        uv: None, transform, spec: lamynus_core::gem::GemSpec::round(4.,2.6).unwrap(), z_offset_mm: 0., spin_deg: 0., surface_flipped: false, gem: None,
    };
    let placements: Vec<_> = preview.placements(&station, 2.).collect::<Result<_, _>>().unwrap();
    assert!(!placements.is_empty());
    for (object, placed) in placements {
        let source = object.transform.point([0.3,0.7,0.2]).unwrap();
        let target = placed.point([0.3,0.7,0.2]).unwrap();
        for axis in 0..3 { assert!((target[axis] - (station.point[axis] + 2. * source[axis])).abs() < 1e-8); }
    }
    assert!(preview.placements(&station, 0.).all(|placement| placement.is_err()));
    assert_eq!(coordinator.snapshot(), before);
    drop(preview);
    assert_eq!(coordinator.snapshot(), before);
    assert_eq!(coordinator.external_reserved_bytes(lamynus_core::budget::memory::MemoryClass::CpuCache), baseline);
    let stale_preview = object_library::stage_object(&item, &host, &coordinator, document, &Cancellation::default()).unwrap();
    let point = lamynus_core::model::Entity::new("new object", lamynus_core::geometry::Geometry::Point([1.,2.,3.]), None);
    let edit = coordinator.prepare(lamynus_core::transaction::TransactionRequest::new("edit", vec![lamynus_core::transaction::Mutation::Insert { document, entity: point }])).unwrap();
    coordinator.commit(edit).unwrap();
    assert!(stale_preview.into_preview(&coordinator).is_err());
    let before = coordinator.snapshot();
    let LibraryItem::Object { path, .. } = &item else { panic!("expected file") };
    let options = lamynus_exchange::ImportOptions { mode: lamynus_exchange::ImportMode::Geometry,
        brep: lamynus_exchange::BrepMode::EditableBestEffort, ..Default::default() };
    let cancel = Cancellation::default();
    let native = host.prepare_native_import(&coordinator, document, path, &options, &cancel).unwrap();
    let source = native.root_entities().first().unwrap();
    let source_id = source.id;
    let mut copy = lamynus_core::model::Entity::new("placed copy", source.geometry.clone(), None);
    copy.placement = source.placement;
    let copy_id = copy.id;
    let (prepared, _) = native.prepare_with_inserts(&coordinator, &cancel, vec![copy]).unwrap();
    assert_eq!(coordinator.snapshot(), before);
    coordinator.commit(prepared).unwrap();
    assert!(coordinator.world().documents[&document].entities.contains_key(&source_id));
    assert!(coordinator.world().documents[&document].entities.contains_key(&copy_id));
    coordinator.undo().unwrap();
    assert!(!coordinator.world().documents[&document].entities.contains_key(&source_id));
    assert!(!coordinator.world().documents[&document].entities.contains_key(&copy_id));
    let before = coordinator.snapshot();
    if let LibraryItem::Object { name, path, bytes, modified, thumbnail } = item {
        let stale = LibraryItem::Object { name, path, bytes: bytes + 1, modified, thumbnail };
        assert!(object_library::stage_object(&stale, &host, &coordinator, document, &Cancellation::default()).is_err());
        assert_eq!(coordinator.snapshot(), before);
    }
}

#[test]
#[ignore = "requires native exchange and local Matrix 9 sample"]
fn browser_curve_row_applies_undoes_and_reopens_for_edit() {
    use lamynus_app::session::{Controller, InvocationOrigin, gem_placement::{ON_CURVE, EDIT_CURVE_ROW, CURVE_ROW_SLOT}};
    use lamynus_core::{geometry::{Curve, Geometry}, model::{Document, Entity}, transaction::Cancellation};
    use sha2::{Digest, Sha256};
    let exe = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/native-exchange/Release/lamynus-exchange-native.exe").canonicalize().unwrap();
    let digest: [u8;32] = Sha256::digest(std::fs::read(&exe).unwrap()).into();
    let host = lamynus_app::three_dm_host::ThreeDmHost::admit(&exe, digest).unwrap();
    let limits = Limits::default();
    let path = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\LinksEtc");
    let item = object_library::list(path, &limits).unwrap().into_iter().find(|x| x.name() == "Box Link").unwrap();
    let row = Entity::new("row", Geometry::Curve(Curve::Line { start: [0.,0.,0.], end: [30.,0.,0.], domain: [0.,1.] }), None);
    let row_id = row.id;
    let mut document = Document::with_template_tolerance("browser row"); document.entities.insert(row_id, row);
    let mut controller = Controller::new(document, limits).unwrap();
    controller.select_objects(&[row_id]).unwrap(); controller.dispatch(ON_CURVE, InvocationOrigin::Cmd).unwrap();
    controller.submit("Count=2").unwrap();
    let count = controller.gem_placement_session().unwrap().preview_stations().count(); assert!(count > 1);
    let staged = object_library::stage_object(&item, &host, controller.coordinator(), controller.document().id, &Cancellation::default()).unwrap();
    let preview = staged.into_preview(controller.coordinator()).unwrap();
    let width = preview.width.unwrap();
    let root_count = preview.staged.roots().len();
    let original = controller.document().entities.clone();
    controller.submit("Count=18").unwrap();
    assert!(controller.gem_browser_apply(&item, &preview, &host).is_err(), "oversized fixed count must not overlap");
    assert_eq!(controller.document().entities, original);
    controller.submit("Count=2").unwrap();
    if let LibraryItem::Object { name, path, bytes, modified, thumbnail } = &item {
        let stale = LibraryItem::Object { name: name.clone(), path: path.clone(), bytes: bytes + 1, modified: *modified, thumbnail: thumbnail.clone() };
        assert!(controller.gem_browser_apply(&stale, &preview, &host).is_err());
        assert_eq!(controller.document().entities, original);
    }
    // A rolled Browser object must use the same row through Apply and reopen.
    controller.submit("Roll=90").unwrap();
    controller.gem_browser_apply(&item, &preview, &host).unwrap();
    let outputs: Vec<_> = controller.document().entities.values().filter(|entity| entity.extension(CURVE_ROW_SLOT).is_some()).map(|entity| entity.id).collect();
    assert_eq!(outputs.len(), count * root_count);
    let check_spacing = |document: &Document| {
        let mut positions: Vec<_> = outputs.iter().map(|id| document.entities[id].placement.0[0][3]).collect();
        positions.sort_by(f64::total_cmp);
        for i in 0..root_count {
            assert!((positions[i + root_count] - positions[i] - 30.).abs() < 1e-7,
                "the two occurrences must span the selected 30 mm line");
        }
    };
    assert!(width < 30.);
    check_spacing(controller.document());
    let filename = std::env::temp_dir().join(format!("lamynus-browser-row-{}.lamx", uuid::Uuid::new_v4()));
    controller.save_archive_for_batch(&filename).unwrap();
    #[cfg(feature = "test-fixtures")]
    {
        let bytes = std::fs::read(&filename).unwrap();
        let brep_host = lamynus_app::brep_restore_host::BrepRestoreHost::admit_packaged(Default::default()).unwrap();
        let native_host = lamynus_app::brep_restore_host::NativeBrepRestoreHost::admit_packaged(Default::default()).unwrap();
        let restored = brep_host.restore_mixed_document(&native_host, controller.coordinator(), &bytes, false,
            0.1, 0.3, lamynus_core::budget::Usage::default(), &Cancellation::default()).unwrap();
        assert_eq!(restored.document(), controller.document());
        assert!(restored.native_display_count() < outputs.len(), "identical sources should share one restored display");
    }
    controller.undo().unwrap(); assert_eq!(controller.document().entities, original);
    let mut reopened = Controller::from_file(&filename, limits).unwrap();
    std::fs::remove_file(&filename).unwrap();
    check_spacing(reopened.document());
    reopened.select_objects(&[outputs[0]]).unwrap(); reopened.dispatch(EDIT_CURVE_ROW, InvocationOrigin::Cmd).unwrap();
    reopened.submit("Size=1").unwrap(); reopened.submit("").unwrap();
    assert!(reopened.document().entities.values().any(|entity| entity.extension(CURVE_ROW_SLOT).is_some()));
    check_spacing(reopened.document());
    reopened.undo().unwrap();
    check_spacing(reopened.document());
}

#[test]
#[ignore = "requires local Stuller 3DM files and exchange worker"]
fn tools_stuller_catalog_reports_available_3dm_sources() {
    use lamynus_core::{model::Document, transaction::{Cancellation,TransactionCoordinator,World}};
    use sha2::{Digest,Sha256};
    let exe=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/native-exchange/Release/lamynus-exchange-native.exe").canonicalize().unwrap();
    let digest:[u8;32]=Sha256::digest(std::fs::read(&exe).unwrap()).into();
    let host=lamynus_app::three_dm_host::ThreeDmHost::admit(&exe,digest).unwrap();
    let limits=lamynus_app::document_limits();
    let doc=Document::with_template_tolerance("library");
    let id=doc.id;
    let co=TransactionCoordinator::new(World::new(vec![doc],&limits).unwrap(),limits).unwrap();
    let root=std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\StullerFindings");
    let mut supported=0;
    let mut empty=0;
    let mut refused=0;
    for dir in ["Bezels","Heads","Jump Rings"] {
        for item in object_library::list(&root.join(dir),&limits).unwrap() {
            let LibraryItem::Object{path,..}=item else {continue;};
            let opt=lamynus_exchange::ImportOptions{mode:lamynus_exchange::ImportMode::Geometry,..Default::default()};
            let result=host.prepare_import_with_metadata(&co,id,&path,&opt,None,&Cancellation::default());
            match result{
                Ok((_,receipt)) if receipt.root_objects>0=>{
                    supported+=1;
                    eprintln!("{dir} {:?} roots {}",path.file_name(),receipt.root_objects);
                },
                Ok((_,receipt))=>{
                    if empty==0 {
                        eprintln!("first empty model, BReps {}, retained {}, diagnostics {:?}",receipt.breps_opaque,receipt.retained_records,
                            receipt.diagnostics.iter().filter(|s|!s.contains("system/default")).take(5).collect::<Vec<_>>());
                    }
                    empty+=1;
                },
                Err(_)=>{refused+=1;}
            }
        }
    }
    eprintln!("available {supported}, empty {empty}, refused {refused}");
    assert!(supported+empty+refused>0);
    assert!(co.world().documents[&id].entities.is_empty());
}
