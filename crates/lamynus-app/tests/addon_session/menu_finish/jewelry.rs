// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;

pub(super) fn mesh_points(entity: &Entity) -> impl Iterator<Item = Point3> + '_ {
    let Geometry::Mesh(m) = &entity.geometry else {
        panic!(
            "expected mesh for {} ({:?})",
            entity.label,
            entity.geometry.kind()
        )
    };
    assert!(!m.faces.is_empty());
    m.vertices
        .iter()
        .map(|&p| entity.placement.point(p).unwrap())
}

#[test]
fn ring_rail() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("rail");
    exercise(
        &fixture,
        &doc,
        (7, "Tools", 0),
        "RingRail",
        |w, r| {
            for arg in [
                "SizeSystem=diameter",
                "Diameter=16mm",
                "CenterX=2",
                "CenterY=-3",
                "CenterZ=4",
            ] {
                w.app.controller.submit(arg).unwrap();
            }
            assert!(w.app.controller.document().entities.is_empty());
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let Geometry::Curve(Curve::Circle { radius, .. }) = &e.geometry else {
                panic!("ring rail")
            };
            assert!((*radius - 8.).abs() < 1e-8);
            for [x, y, z] in points(e) {
                assert!((y + 3.).abs() < 1e-6 && ((x - 2.).hypot(z - 4.) - 8.).abs() < 1e-6);
            }
        },
    );
}

#[test]
fn jump_ring() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("jump ring");
    exercise(
        &fixture,
        &doc,
        (6, "Builder", 8),
        "JumpRing",
        |w, r| {
            for arg in [
                "RailProfileHeight=6",
                "RailProfileWidth=6",
                "ShapeProfileDepth=1",
                "ShapeProfileWidth=1",
            ] {
                w.app
                    .controller
                    .submit(arg)
                    .unwrap_or_else(|e| panic!("{arg}: {e:?}"));
            }
            assert!(w.app.controller.document().entities.is_empty());
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            // Ø6 inner, Ø8 outer. All vertices lie on the radius 0.5 tube.
            let (mut min, mut max) = (f64::INFINITY, 0f64);
            for [x, y, z] in mesh_points(e) {
                let d = x.hypot(y);
                min = min.min(d);
                max = max.max(d);
                assert!(((d - 3.5).hypot(z) - 0.5).abs() < 1e-5);
            }
            assert!((min - 3.).abs() < 1e-6 && (max - 4.).abs() < 1e-6);
        },
    );
}

// No explicit Size override. A new shape must use its own catalog depth
// and corners just as a click on the corresponding shape tile does.
#[test]
fn gem_loader_asscher_aliases() {
    use lamynus_core::gem::{GemCut, GemLibrary, GemShape};
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("Asscher");
    let library = GemLibrary::canonical();
    let shape = GemShape::EmeraldSquare;
    let cut = GemCut::Diamond;
    let asset = library.asset(shape, cut).unwrap();
    let size = library.nearest_size(shape, cut, 6.).unwrap();
    for selector in ["Shape=Asscher", "Cut=Asscher", "Shape=Emerald Square"] {
        exercise(
            &fixture,
            &doc,
            (8, "Gems", 0),
            "GemLoader",
            |w, r| {
                for option in ["BRep=Off", "Material=tanzanite", selector] {
                    w.app.controller.submit(option).unwrap();
                }
                let session = w.app.controller.gem_session().unwrap();
                assert!(asset.size_page_range(session.size_page).contains(&session.size_index));
                assert_eq!(session.size().unwrap(), *size);
                w.enter(r);
            },
            |c| {
                let stone = outputs(&doc, c, 1)[0];
                let gem = lamynus_core::gem::gem_record_in(c.document(), stone.id).unwrap();
                assert_eq!(gem.material, "tanzanite");
                assert_eq!(gem.spec.shape, shape);
                assert_eq!(gem.spec.cut, cut);
                assert_eq!([gem.spec.length_mm, gem.spec.width_mm], [size.length_mm, size.width_mm]);
                assert!((gem.spec.depth_mm() - size.depth_mm).abs() < 1e-9);
                assert!((gem.spec.corner_mm - shape.default_corner_ratio() * size.span_mm()).abs() < 1e-9);
            },
        );
    }
}

// One committed sample per documented cut, rotating through all twelve
// material names. The BRep case is measured separately in gem_loader.
#[test]
fn gem_loader_manual_choices() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("Gem Loader choices");
    let choices = [
        ("round", "diamond"),
        ("oval", "moissanite"),
        ("princess", "cz"),
        ("cushion", "ruby"),
        ("emerald", "sapphire"),
        ("asscher", "emerald"),
        ("baguette", "amethyst"),
        ("marquise", "topaz"),
        ("pear", "garnet"),
        ("heart", "aquamarine"),
        ("trillion", "peridot"),
        ("radiant", "tanzanite"),
        ("cabochon_round", "diamond"),
        ("cabochon_oval", "sapphire"),
    ];
    for (cut, material) in choices {
        exercise(
            &fixture,
            &doc,
            (8, "Gems", 0),
            "GemLoader",
            |w, r| {
                for option in [
                    "BRep=Off".to_owned(),
                    format!("Cut={cut}"),
                    "Size=3".to_owned(),
                    "Width=0".to_owned(),
                    format!("Material={material}"),
                ] {
                    w.app.controller.submit(&option)
                        .unwrap_or_else(|e| panic!("{cut} {r:?} {option} {e:?}"));
                }
                w.point(r, [-3., 1., 0.]);
                w.app.controller.submit("U").unwrap();
                w.point(r, [2., -1., 0.]);
                assert!(w.app.controller.document().entities.is_empty());
                w.enter(r);
            },
            |c| {
                let stone = outputs(&doc, c, 1)[0];
                let gem = lamynus_core::gem::gem_record_in(c.document(), stone.id).unwrap();
                let shape = if cut == "asscher" { "emerald-square" }
                    else { cut.strip_prefix("cabochon_").unwrap_or(cut) };
                assert_eq!(gem.spec.shape.tag(), shape, "{cut}");
                assert_eq!(gem.spec.cut == lamynus_core::gem::GemCut::Cabochon, cut.starts_with("cabochon_"));
                assert_eq!(gem.material, material);
                assert_eq!(Some(gem.color), lamynus_app::session::gem::material_color(material));
                assert!(lamynus_core::gem_edits::material_density(material).is_some());
                assert!((gem.spec.length_mm / gem.spec.width_mm - gem.spec.shape.default_aspect()).abs() < 1e-7);
                assert!((gem.spec.width_mm - 3.).abs() < 1e-7);
                let row = c.gem_row_from_ids(&[stone.id], false).unwrap();
                near(row.stones[0].center, [2., -1., 0.], 0.001);
                let [lo, hi] = bounds(stone);
                assert!(hi.iter().zip(lo).all(|(max, min)| *max > min));
                eprintln!("gem-choice {cut} {material} {:?}", gem.spec.shape);
            },
        );
    }
}

#[test]
fn gem_loader() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("loader");
    exercise(
        &fixture,
        &doc,
        (8, "Gems", 0),
        "GemLoader",
        |w, r| {
            w.app.controller.submit("Length=4").unwrap();
            w.point(r, [2., -1., 0.]);
            assert!(w.app.controller.document().entities.is_empty());
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let record = lamynus_core::gem::gem_record_in(c.document(), e.id).unwrap();
            assert!((record.spec.length_mm - 4.).abs() < 1e-6);
            assert!((record.spec.width_mm - 4.).abs() < 1e-6);
            let stone = c.gem_row_from_ids(&[e.id], false).unwrap();
            near(stone.stones[0].center, [2., -1., 0.], 0.001);
            match &e.geometry {
                #[cfg(feature = "occt-brep")]
                Geometry::Brep(body) => {
                    let m = lamynus_kernel::creation::measure(body, &Limits::default()).unwrap();
                    assert!(m.closed && m.solids == 1 && m.naked_edges == 0);
                    let b = m.bounds_mm;
                    assert!(
                        (b[3] - b[0] - 4.).abs() < 0.001 && (b[4] - b[1] - 4.).abs() < 0.001,
                        "{b:?}"
                    );
                }
                _ => {
                    let radius = mesh_points(e)
                        .map(|[x, y, _]| (x - 2.).hypot(y + 1.))
                        .fold(0., f64::max);
                    assert!((radius - 2.).abs() < 0.001);
                }
            }
        },
    );
}

pub(super) fn stone(fixture: &Fixture, size: &str) -> (Document, ObjectId) {
    let mut w = fixture.window(&Document::with_template_tolerance("input stone"));
    let c = &mut w.app.controller;
    for t in ["GemLoader", size, "BRep=Off", "2,-1,1", ""] {
        c.submit(t).unwrap();
    }
    assert_eq!(c.document().entities.len(), 1);
    let id = *c.document().entities.keys().next().unwrap();
    near(
        c.gem_row_from_ids(&[id], false).unwrap().stones[0].center,
        [2., -1., 1.],
        1e-6,
    );
    (c.document().clone(), id)
}

#[test]
fn gem_cutter() {
    let fixture = Fixture::new();
    let (doc, id) = stone(&fixture, "Size=2");
    exercise(
        &fixture,
        &doc,
        (10, "Cutters", 0),
        "gvAzureCutter",
        |w, r| {
            w.pick(r, &[id], ViewId::LookingDown, [2., -1., 1.]);
            w.app.controller.submit("GirdleScale=120").unwrap();
            assert_eq!(w.app.controller.document().entities, doc.entities);
            w.enter(r);
        },
        |c| {
            let source = &c.document().entities[&id];
            assert_eq!(source.geometry, doc.entities[&id].geometry);
            assert_eq!(source.placement, doc.entities[&id].placement);
            assert!(source.extension("lamynus.settings.addon_styles").is_some());
            assert_eq!(c.document().entities.len(), 2);
            let e = c.document().entities.values().find(|e| e.id != id).unwrap();
            let mut radius = 0f64;
            let mut top = f64::NEG_INFINITY;
            for [x, y, z] in mesh_points(e) {
                top = top.max(z);
                radius = radius.max((x - 2.).hypot(y + 1.));
            }
            assert!(
                (top - 2.).abs() < 1e-6 && (radius - 1.2).abs() < 1e-6,
                "{top} {radius}"
            );
        },
    );
}

#[test]
fn head() {
    setting(true);
}
#[test]
fn bezel() {
    setting(false);
}

fn setting(head: bool) {
    let fixture = Fixture::new();
    let (doc, id) = stone(&fixture, "Size=6");
    let (slot, cmd) = if head {
        (0, "gvHeadBuilder")
    } else {
        (1, "gvBezelBuilder")
    };
    exercise_with_setup(
        &fixture,
        &doc,
        (9, "Setting", slot),
        cmd,
        |w, r| {
            w.pick(r, &[id], ViewId::LookingDown, [2., -1., 1.]);
            assert!(w.app.controller.selected().contains(&id));
        },
        |w, r| {
            assert_eq!(w.app.controller.document().entities, doc.entities);
            w.enter(r);
        },
        |c| {
            let source = &c.document().entities[&id];
            assert_eq!(source.placement, doc.entities[&id].placement);
            if head {
                assert!(source.extension("lamynus.settings.head.seat").is_some());
            } else {
                assert_eq!(source.geometry, doc.entities[&id].geometry);
            }
            let bodies: Vec<_> = c
                .document()
                .entities
                .values()
                .filter(|e| e.id != id)
                .collect();
            assert_eq!(bodies.len(), if head { 6 } else { 2 });
            if head {
                assert_eq!(
                    bodies
                        .iter()
                        .filter(|e| e.label.starts_with("Prong"))
                        .count(),
                    4
                );
                assert_eq!(
                    bodies
                        .iter()
                        .filter(|e| e.label.starts_with("Gallery Rail"))
                        .count(),
                    2
                );
            } else {
                assert!(bodies.iter().any(|e| e.label == "Finger Rail"));
                assert!(bodies.iter().any(|e| e.label == "Bezel"));
            }
            for e in bodies {
                let Geometry::Mesh(m) = &e.geometry else {
                    panic!("expected setting body")
                };
                assert!(lamynus_core::settings::inspect_solid(m).unwrap().volume_mm3 > 0.);
                if e.label == "Finger Rail" {
                    continue;
                }
                let mut zmax = f64::NEG_INFINITY;
                let mut zmin = f64::INFINITY;
                for [x, y, z] in mesh_points(e) {
                    let radius = (x - 2.).hypot(y + 1.);
                    assert!(
                        (1.0..4.5).contains(&radius),
                        "{cmd} {} radius {radius}",
                        e.label
                    );
                    zmax = zmax.max(z);
                    zmin = zmin.min(z);
                }
                if head {
                    assert!(
                        zmin < 1. && (e.label.starts_with("Gallery Rail") || zmax > 1.),
                        "{cmd} {} {zmin} {zmax}",
                        e.label
                    );
                } else {
                    assert!((zmin + 0.1).abs() < 1e-6 && (zmax - 1.).abs() < 1e-6);
                }
            }
        },
    );
}

#[test]
fn setting_scallop() {
    scallop((9, "Setting", 4));
}

#[test]
fn cutter_scallop() {
    scallop((10, "Cutters", 6));
}

fn scallop(menu: (usize, &str, usize)) {
    let fixture = Fixture::new();
    let (doc, id) = stone(&fixture, "Size=6");
    exercise_with_setup(
        &fixture,
        &doc,
        menu,
        "gvBezelCutter",
        |w, r| {
            w.pick(r, &[id], ViewId::LookingDown, [2., -1., 1.]);
        },
        |w, r| w.enter(r),
        |c| {
            let mut angles = Vec::new();
            for e in outputs(&doc, c, 12) {
                assert!(e.extension("lamynus.settings.scallop").is_some());
                let Geometry::Mesh(m) = &e.geometry else {
                    panic!("expected cutter")
                };
                assert!(lamynus_core::settings::inspect_solid(m).unwrap().volume_mm3 > 0.);
                let mut center = [0.; 3];
                for p in mesh_points(e) {
                    for i in 0..3 {
                        center[i] += p[i] / m.vertices.len() as f64;
                    }
                }
                angles.push((center[1] + 1.).atan2(center[0] - 2.));
            }
            angles.sort_by(f64::total_cmp);
            // Twelve equal distances along a faceted girdle. Every third
            // cutter rotates by a quarter turn, with three distinct stations.
            for i in 0..12 {
                let next = (angles[(i + 1) % 12] - angles[i]).rem_euclid(std::f64::consts::TAU);
                let quarter = (angles[(i + 3) % 12] - angles[i]).rem_euclid(std::f64::consts::TAU);
                assert!((28.0..32.0).contains(&next.to_degrees()));
                assert!((quarter - std::f64::consts::FRAC_PI_2).abs() < 1e-6);
            }
        },
    );
}

pub(super) fn bounds(e: &Entity) -> [Point3; 2] {
    #[cfg(feature = "occt-brep")]
    if let Geometry::Brep(b) = &e.geometry {
        let m = lamynus_kernel::creation::measure(b, &Limits::default()).unwrap();
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for mask in 0..8 {
            let p = e
                .placement
                .point(std::array::from_fn(|i| {
                    m.bounds_mm[i + 3 * ((mask >> i) & 1)]
                }))
                .unwrap();
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        return [lo, hi];
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in mesh_points(e) {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    [lo, hi]
}
fn center(e: &Entity) -> Point3 {
    let [lo, hi] = bounds(e);
    std::array::from_fn(|i| (lo[i] + hi[i]) / 2.)
}

pub(super) fn row(fixture: &Fixture, xs: &[f64]) -> (Document, Vec<ObjectId>) {
    let mut w = fixture.window(&Document::with_template_tolerance("round stones on X"));
    let c = &mut w.app.controller;
    let mut ids: Vec<ObjectId> = Vec::new();
    for x in xs {
        c.clear_selection();
        for t in ["GemLoader", "Size=2", "BRep=Off", &format!("{x},0,0"), ""] {
            c.submit(t).unwrap();
        }
        let id = *c
            .document()
            .entities
            .keys()
            .find(|id| !ids.contains(*id))
            .unwrap();
        near(
            c.gem_row_from_ids(&[id], false).unwrap().stones[0].center,
            [*x, 0., 0.],
            1e-6,
        );
        ids.push(id);
    }
    (c.document().clone(), ids)
}

fn new_parts<'a>(doc: &Document, c: &'a Controller) -> Vec<&'a Entity> {
    for (id, e) in &doc.entities {
        assert_eq!(e.geometry, c.document().entities[id].geometry);
        assert_eq!(e.placement, c.document().entities[id].placement);
    }
    c.document()
        .entities
        .values()
        .filter(|e| !doc.entities.contains_key(&e.id))
        .collect()
}

#[test]
fn channel() {
    gem_line(10, 3, "gvChannelBuilder");
}
#[test]
fn micro_prong() {
    gem_line(10, 4, "gvMicroProngCutter");
}
#[test]
fn bright_channel() {
    gem_line(10, 5, "gvBrightCutChannel");
}
#[test]
fn bright_cutter() {
    gem_line(10, 6, "gvBrightCutter");
}
#[test]
fn borders() {
    gem_line(9, 12, "gvChannelBorder");
}
#[test]
fn metal_piece() {
    gem_line(9, 10, "gvMetalPiece");
}

fn gem_line(tab: usize, slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let xs = [-2.5, 0., 2.5];
    let (doc, ids) = row(&fixture, &xs);
    exercise(
        &fixture,
        &doc,
        (tab, if tab == 10 { "Cutters" } else { "Setting" }, slot - 1),
        cmd,
        |w, r| {
            for (i, x) in xs.into_iter().enumerate() {
                w.pick(r, &ids[..=i], ViewId::LookingDown, [x, 0., 0.]);
            }
            if tab == 9 {
                w.enter(r);
                w.app
                    .controller
                    .submit(if slot == 12 {
                        "Offset=0.2"
                    } else {
                        "Mode=Outside"
                    })
                    .unwrap();
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut parts = new_parts(&doc, c);
            match slot {
                3 | 5 => {
                    assert_eq!(parts.len(), 1);
                    let [lo, hi] = bounds(parts[0]);
                    let half = if slot == 3 { 1. } else { 1.3 };
                    near(lo, [-4., -half, -1.4], 0.001);
                    near(hi, [4., half, 0.8], 0.001);
                }
                4 => {
                    assert_eq!(parts.len(), 2);
                    parts.sort_by(|a, b| center(a)[0].total_cmp(&center(b)[0]));
                    for (e, x) in parts.iter().zip([-1.25, 1.25]) {
                        let [lo, hi] = bounds(e);
                        near(lo, [x - 0.65, -0.3, -1.6], 0.001);
                        near(hi, [x + 0.65, 0.3, 1.2], 0.001);
                    }
                }
                6 => {
                    assert_eq!(parts.len(), 2);
                    parts.sort_by(|a, b| center(a)[1].total_cmp(&center(b)[1]));
                    for (e, y) in parts.iter().zip([-1.4, 1.4]) {
                        let [lo, hi] = bounds(e);
                        near(lo, [-3.8, y - 0.3, -0.3], 0.001);
                        near(hi, [3.8, y + 0.3, 0.1], 0.001);
                    }
                }
                12 => {
                    assert_eq!(parts.len(), 2);
                    let mut sides = Vec::new();
                    for e in parts {
                        let ps = points(e);
                        for p in &ps {
                            near(*p, [p[0], ps[0][1], 0.], 0.001);
                        }
                        assert!((ps[0][0] - ps[64][0]).abs() >= 4.999);
                        sides.push(ps[0][1]);
                    }
                    sides.sort_by(f64::total_cmp);
                    near([sides[0], sides[1], 0.], [-1.2, 1.2, 0.], 0.001);
                }
                _ => {
                    assert_eq!(parts.len(), 2);
                    parts.sort_by(|a, b| center(a)[1].total_cmp(&center(b)[1]));
                    for (e, y) in parts.iter().zip([-1.4, 1.4]) {
                        let [lo, hi] = bounds(e);
                        near(lo, [-2.5, y - 0.4, -1.2], 0.001);
                        near(hi, [2.5, y + 0.4, 1.], 0.001);
                    }
                }
            }
        },
    );
}

#[test]
fn library() {
    let fixture = Fixture::new();
    let (doc, a) = stone(&fixture, "Size=2");
    exercise(
        &fixture,
        &doc,
        (10, "Cutters", 1),
        "GemCutterLibrary",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [2., -1., 1.]);
            w.app.controller.submit("ScaleXY=120").unwrap();
            w.confirm_beside_dialog(r);
        },
        |c| {
            let parts = new_parts(&doc, c);
            assert_eq!(parts.len(), 1);
            let [lo, hi] = bounds(parts[0]);
            near(hi, [3.26, 0.26, 2.], 0.001);
            near(lo, [0.74, -2.26, lo[2]], 0.001);
            assert!(lo[2] < 1.);
        },
    );
}

#[test]
fn finger_cylinder() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("finger rail");
    let a = add(
        &mut doc,
        Geometry::Curve(Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 0., 1.],
            radius: 4.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    exercise(
        &fixture,
        &doc,
        (10, "Cutters", 7),
        "gvCutRingRail",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [4., 0., 0.]);
            w.app.controller.submit("Length=12").unwrap();
            w.confirm_beside_dialog(r);
        },
        |c| {
            let [lo, hi] = bounds(outputs(&doc, c, 1)[0]);
            near(lo, [-4., -6., -4.], 0.001);
            near(hi, [4., 6., 4.], 0.001);
        },
    );
}

#[test]
fn cube() {
    let fixture = Fixture::new();
    let doc = Document::with_template_tolerance("cube");
    exercise(
        &fixture,
        &doc,
        (10, "Cutters", 8),
        "CubeCutter",
        |w, r| {
            for t in ["X=2", "Y=4", "Z=6"] {
                w.app.controller.submit(t).unwrap();
            }
            w.point(r, [2., 1., 0.]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let [lo, hi] = bounds(outputs(&doc, c, 1)[0]);
            near(lo, [1., -1., -3.], 0.001);
            near(hi, [3., 3., 3.], 0.001);
        },
    );
}

#[test]
fn quad_flip() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("quadrants");
    let a = line(&mut doc, [1., 2., 1.], [3., 4., 1.]);
    exercise(
        &fixture,
        &doc,
        (10, "Cutters", 9),
        "QuadFlip",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [2., 3., 1.]);
            w.enter(r);
        },
        |c| {
            let parts = outputs(&doc, c, 3);
            for (x, y) in [(1., -1.), (-1., 1.), (-1., -1.)] {
                let e = parts
                    .iter()
                    .find(|e| {
                        let p = points(e)[32];
                        p[0] * x > 0. && p[1] * y > 0.
                    })
                    .unwrap();
                check_segment(e, [x, 2. * y, 1.], [3. * x, 4. * y, 1.], 0.001);
            }
        },
    );
}

#[test]
fn bead_curve() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("milgrain");
    let a = line(&mut doc, [-5., 0., 0.], [5., 0., 0.]);
    exercise(
        &fixture,
        &doc,
        (9, "Setting", 10),
        "gvBeadOnCrv",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 0., 0.]);
            w.enter(r);
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut beads = outputs(&doc, c, 21);
            beads.sort_by(|a, b| center(a)[0].total_cmp(&center(b)[0]));
            for (i, e) in beads.iter().enumerate() {
                let p = center(e);
                near(p, [(i as f64 - 10.) * 0.5, 0., 0.], 0.001);
                let [lo, hi] = bounds(e);
                assert!((hi[0] - lo[0] - 0.4).abs() < 0.01);
            }
        },
    );
}

#[test]
fn clay_bezel() {
    let f = Fixture::new();
    let (doc, a) = stone(&f, "Size=3");
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", 2),
        "ClayBezel",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [2., -1., 1.]),
        |w, r| {
            for text in ["SeatLength=0.5", "SeatAngle=30", "DomeHeight=0.65"] {
                w.app.controller.submit(text).unwrap();
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let parts = new_parts(&doc, c);
            assert_eq!(parts.len(), 1);
            let [lo, hi] = bounds(parts[0]);
            assert!(hi[0] - lo[0] > 3. && hi[1] - lo[1] > 3.);
            near(
                [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2., hi[2]],
                [2., -1., 1.95],
                0.001,
            );
            assert!(
                c.document().entities[&a]
                    .extension(lamynus_core::model::SETTING_STYLES_SLOT)
                    .is_some()
            );
        },
    );
}
#[test]
fn prong_reset_single_stone() {
    use lamynus_app::session::settings_commands::SettingsDraft;
    use lamynus_core::settings::prong::{ProngMode, ProngParams};
    let f = Fixture::new();
    let (doc, ids) = row(&f, &[0.]);
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", 5),
        "gvProngAdder",
        |w, r| w.pick(r, &ids, ViewId::LookingDown, [0.; 3]),
        |w, r| {
            w.app.controller.submit("Diameter=0.6").unwrap();
            w.rest();
            fn scroll(w: &mut Window, label: &str, delta: f32) {
                let pos = panel_label(w, label)
                    .unwrap_or_else(|| panic!("missing scroll target {label} {}", w.note()));
                w.frame(vec![
                    Event::PointerMoved(pos),
                    Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., delta),
                        phase: egui::TouchPhase::Move,
                        modifiers: Modifiers::NONE,
                    },
                ]);
                for _ in 0..4 {
                    w.rest();
                }
            }
            // Icon History reuses the panel scrolled to Apply on the previous run.
            if r == Route::History && panel_label(w, "Load Gems").is_none() {
                scroll(w, "Save Style", 1400.);
            }
            // Flow needs a second stone. A one-stone North preview must not
            // remain committable while the command is waiting for that pick.
            if r == Route::Cmd {
                w.app.controller.submit("Family=Flow").unwrap();
            } else {
                click_panel_label(w, "Gem Flow");
            }
            let SettingsDraft::Prongs { params, set, row, pick_gems, .. } =
                &w.app.controller.settings_pending().unwrap().draft
            else {
                panic!("missing flow preview")
            };
            assert_eq!(params.mode, ProngMode::GEM_FLOW_DEFAULT);
            assert!(row.is_none() && set.count() == 0 && *pick_gems, "{r:?}");
            assert!(w.app.controller.prompt().contains("second gem"));
            if r != Route::Cmd {
                assert!(w.app.status_line().contains("1 gem picked"), "{}", w.note());
            }
            if r == Route::Cmd {
                w.app.controller.submit("Family=North").unwrap();
            } else {
                click_panel_label(w, "Gem North");
                assert!(w.app.status_line().contains("4 prongs"), "{}", w.note());
            }
            w.rest();
            if panel_label(w, "Drop").is_none() {
                scroll(w, "Load Gems", -200.);
            }
            let mut input = lamynus_app::ui::menu_test_input(vec![]);
            eframe::App::raw_input_hook(&mut w.app, &w.ctx, &mut input);
            let frame = w.ctx.run_ui(input, |ui| w.app.show(ui));
            // DragValue paints the numeric value and its suffix separately.
            let fields: Vec<_> = frame
                .shapes
                .iter()
                .filter_map(|s| {
                    let egui::Shape::Text(t) = &s.shape else {
                        return None;
                    };
                    let rect = Rect::from_min_size(t.pos, t.galley.size());
                    s.clip_rect
                        .contains_rect(rect)
                        .then_some((t.galley.text(), rect))
                })
                .collect();
            for label in ["Large Prong Diameter", "Small Prong Diameter"] {
                let (_, row) = fields
                    .iter()
                    .find(|(text, _)| *text == label)
                    .unwrap_or_else(|| panic!("{r:?} hidden label {label}"));
                let on_row = |rect: &Rect| (rect.center().y - row.center().y).abs() < 2.;
                let (_, number) = fields
                    .iter()
                    .find(|(text, rect)| {
                        *text == "0.60" && on_row(rect) && rect.left() > row.right()
                    })
                    .unwrap_or_else(|| panic!("{r:?} hidden value for {label}"));
                assert!(
                    fields.iter().any(|(text, rect)| {
                        text.trim() == "mm"
                            && on_row(rect)
                            && (rect.left() - number.right()).abs() < 1.
                    }),
                    "{r:?} hidden unit for {label}"
                );
            }
            if r == Route::Cmd {
                w.app.controller.submit("Reset").unwrap();
            } else {
                w.rest();
                let reset = w.app.command_option_token_rect("Reset").unwrap();
                w.click(reset.center(), PointerButton::Primary);
            }
            let SettingsDraft::Prongs { params, set, .. } =
                &w.app.controller.settings_pending().unwrap().draft
            else {
                panic!("missing prong preview")
            };
            assert_eq!(
                *params,
                ProngParams {
                    mode: ProngMode::GEM_NORTH_DEFAULT,
                    ..Default::default()
                }
            );
            assert_eq!(set.count(), 4);
            assert_eq!(w.app.controller.coordinator().undo_len(), 0);
            if r == Route::Cmd {
                w.confirm_beside_dialog(r);
            } else {
                scroll(w, "Large Prong Diameter", -1400.);
                let save = panel_label(w, "Save Style").expect("visible last field");
                let apply = panel_label(w, "Apply").expect("visible footer");
                let cancel = panel_label(w, "Cancel").expect("visible cancel");
                assert!(apply.y > save.y + 18., "{r:?} {apply:?} above {save:?}");
                assert!((apply.y - cancel.y).abs() < 2. && cancel.x > apply.x);
                w.click(apply, PointerButton::Primary);
            }
        },
        |c| {
            for e in outputs(&doc, c, 4) {
                let [lo, hi] = bounds(e);
                near([hi[0] - lo[0], lo[2], hi[2]], [1., -0.5, 1.], 0.005);
            }
        },
    );
}

#[test]
fn prongs() {
    let f = Fixture::new();
    let (doc, ids) = row(&f, &[0.]);
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", 5),
        "gvProngAdder",
        |w, r| w.pick(r, &ids, ViewId::LookingDown, [0.; 3]),
        |w, r| {
            for t in [
                "Mode=4 Prongs 0 Degrees",
                "Diameter=0.8",
                "Height=1.5",
                "Drop=0.4",
            ] {
                w.app.controller.submit(t).unwrap();
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let mut angles = Vec::new();
            for e in outputs(&doc, c, 4) {
                let [lo, hi] = bounds(e);
                let [x, y, _] = center(e);
                angles.push(y.atan2(x));
                assert!((0.55..1.45).contains(&x.hypot(y)));
                near([hi[0] - lo[0], lo[2], hi[2]], [0.8, -0.4, 1.5], 0.005);
            }
            angles.sort_by(f64::total_cmp);
            // Gem North 0° places a close pair on each side of the stone.
            let delta = 2. * (0.4f64 / 1.4).asin();
            let mut gaps: Vec<_> = (0..4)
                .map(|i| (angles[(i + 1) % 4] - angles[i]).rem_euclid(std::f64::consts::TAU))
                .collect();
            gaps.sort_by(f64::total_cmp);
            for (gap, expected) in gaps.iter().zip([
                delta,
                delta,
                std::f64::consts::PI - delta,
                std::f64::consts::PI - delta,
            ]) {
                assert!((gap - expected).abs() < 0.001, "{gaps:?}");
            }
        },
    );
}

pub(super) fn prong_source(f: &Fixture) -> (Document, ObjectId, Point3) {
    let (doc, ids) = row(f, &[0.]);
    let mut source = f.window(&doc);
    let c = &mut source.app.controller;
    c.select_objects(&ids).unwrap();
    for t in ["gvProngAdder", "Mode=4 Prongs 0 Degrees", ""] {
        c.submit(t).unwrap();
    }
    let doc = c.document().clone();
    let selected = doc
        .entities
        .values()
        .find(|e| !ids.contains(&e.id))
        .unwrap();
    let p = center(selected);
    let id = selected.id;
    (doc, id, p)
}

#[test]
fn prong_editor() {
    let f = Fixture::new();
    let (doc, id, p) = prong_source(&f);
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", 6),
        "gvProngEditor",
        |w, r| w.pick(r, &[id], ViewId::LookingDown, p),
        |w, r| {
            w.app.controller.submit("Diameter=1.4").unwrap();
            w.confirm_beside_dialog(r);
        },
        |c| {
            let out = &c.document().entities;
            assert_eq!(out.len(), doc.entities.len());
            for (key, e) in &doc.entities {
                if *key != id {
                    assert_eq!(out[key], *e);
                }
            }
            let [lo, hi] = bounds(&out[&id]);
            near([hi[0] - lo[0], hi[1] - lo[1], 0.], [1.4, 1.4, 0.], 0.01);
        },
    );
}
#[test]
fn surface_prong() {
    on_patch(true);
}
#[test]
fn surface_bead() {
    on_patch(false);
}
fn on_patch(prong: bool) {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("flat setting surface");
    let a = patch(&mut doc);
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", if prong { 7 } else { 8 }),
        if prong {
            "gvProngOnSurface"
        } else {
            "gvOrientOnSurface"
        },
        |w, r| {
            w.app
                .controller
                .workspace
                .views
                .get_mut(&ViewId::LookingDown)
                .unwrap()
                .camera =
                lamynus_scene::camera::Camera::orthographic([0., 0., 100.], [0.; 3], [0., 1., 0.], 9.)
                    .unwrap();
            w.rest();
            w.pick(r, &[a], ViewId::LookingDown, [0., 0., 1.]);
        },
        |w, r| {
            if r == Route::Cmd && prong {
                w.app.controller.submit("UV=0.9,0.25").unwrap();
            } else {
                w.app.set_object_snaps_enabled(false);
                let p = w.pos([4., -1.5, 1.]);
                w.click(p, PointerButton::Primary);
                if prong {
                    use lamynus_app::session::settings_commands::SettingsDraft;
                    let SettingsDraft::ProngSurface { placed, .. } =
                        &w.app.controller.settings_pending().unwrap().draft
                    else {
                        panic!()
                    };
                    assert_eq!(
                        placed.len(),
                        1,
                        "{r:?}: {p:?} {:?} {} {:?}",
                        w.app.view_rects[&ViewId::LookingDown],
                        w.note(),
                        w.ctx.layer_id_at(p)
                    );
                }
            }
            w.confirm_beside_dialog(r);
        },
        |c| {
            let [lo, hi] = bounds(outputs(&doc, c, 1)[0]);
            let radius = if prong { 0.5 } else { 0.4 };
            near(
                lo,
                [4. - radius, -1.5 - radius, if prong { 1. } else { 0.6 }],
                0.012,
            );
            near(
                hi,
                [4. + radius, -1.5 + radius, if prong { 2. } else { 1.4 }],
                0.012,
            );
        },
    );
}
#[test]
fn pull_rail() {
    let f = Fixture::new();
    let mut doc = Document::with_template_tolerance("finger rail");
    let rail = add(
        &mut doc,
        Geometry::Curve(Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 0., 1.],
            radius: 4.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    doc.entities.get_mut(&rail).unwrap().label = "Ring Rail".into();
    let a = add(
        &mut doc,
        Geometry::Mesh(lamynus_core::settings::sphere([0.; 3], 0.6, 16).unwrap()),
    );
    doc.entities.get_mut(&a).unwrap().placement =
        lamynus_core::geometry::Transform::translation([6., 0., 0.]);
    exercise_with_setup(
        &f,
        &doc,
        (9, "Setting", 3),
        "gvPullToRail",
        |w, r| w.pick(r, &[a], ViewId::LookingDown, [6., 0., 0.]),
        |w, r| w.enter(r),
        |c| {
            let out = &c.document().entities;
            assert_eq!(out.len(), 2);
            assert_eq!(out[&rail], doc.entities[&rail]);
            assert_eq!(out[&a].geometry, doc.entities[&a].geometry);
            near(center(&out[&a]), [4., 0., 0.], 0.001);
        },
    );
}
