// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix Book 1, Surface Tools. Evaluate the result between the corners.
use super::*;

fn grid(e: &Entity) -> Vec<Point3> {
    let Geometry::Surface(s) = &e.geometry else {
        panic!("Expected a surface, got {:?}", e.geometry.kind())
    };
    let limits = Limits::default();
    s.validate(&limits).unwrap();
    let mut ps = Vec::new();
    for i in 0..=8 {
        for j in 0..=8 {
            let [u, v] = std::array::from_fn(|k| {
                let [a, b] = s.domain[k];
                let step = if k == 0 { i } else { j };
                (a * (8 - step) as f64 + b * step as f64) / 8.
            });
            let p = lamynus_core::surface_kernel::evaluate(s, u, v, &limits).unwrap();
            ps.push(e.placement.point(p).unwrap());
        }
    }
    ps
}

fn rectangle(e: &Entity, a: Point3, b: Point3) {
    let ps = grid(e);
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in &ps {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    near(lo, a, 0.001);
    near(hi, b, 0.001);
    near(ps[40], std::array::from_fn(|i| (a[i] + b[i]) / 2.), 0.001);
    for corner in [ps[0], ps[8], ps[72], ps[80]] {
        for i in 0..3 {
            assert!((corner[i] - a[i]).abs().min((corner[i] - b[i]).abs()) < 0.001);
        }
    }
}

#[test]
fn loft() {
    sections(true);
}

#[test]
fn patch_curves() {
    sections(false);
}

fn sections(loft: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("sections");
    let a = line(&mut doc, [-4., -3., 0.], [4., -3., 0.]);
    let b = line(&mut doc, [-4., 3., 0.], [4., 3., 0.]);
    let (slot, cmd) = if loft { (8, "Loft") } else { (11, "Patch") };
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., -3., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 3., 0.]);
            if loft {
                w.enter(r);
            } else {
                w.confirm_beside_dialog(r);
            }
        },
        |c| {
            // Patch extends the fit domain by 2% on each side.
            let (x, y) = if loft { (4., 3.) } else { (4.16, 3.12) };
            rectangle(outputs(&doc, c, 1)[0], [-x, -y, 0.], [x, y, 0.]);
        },
    );
}

#[test]
fn tween_surfaces() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("tween surfaces");
    let a = patch(&mut doc);
    let b = patch(&mut doc);
    doc.entities.get_mut(&b).unwrap().placement =
        lamynus_core::geometry::Transform::translation([0., 0., 4.]);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 19),
        "TweenSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [0., 0., 1.]);
            w.pick(r, &[a, b], ViewId::ThroughFinger, [0., 0., 5.]);
            w.enter(r);
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-5., -3., 3.], [5., 3., 3.]),
    );
}

#[test]
fn offset_surfaces() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("offset surfaces");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 24),
        "OffsetSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.app.controller.submit("BothSides=Yes").unwrap();
            w.app.controller.submit("2").unwrap();
        },
        |c| {
            let mut es = outputs(&doc, c, 2);
            es.sort_by(|a, b| grid(a)[0][2].total_cmp(&grid(b)[0][2]));
            for (e, z) in es.into_iter().zip([-1., 3.]) {
                rectangle(e, [-5., -3., z], [5., 3., z]);
            }
        },
    );
}

#[test]
fn extrude_all() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("extrude");
    let a = line(&mut doc, [-4., -3., 0.], [4., -3., 0.]);
    let b = line(&mut doc, [-4., 3., 0.], [4., 3., 0.]);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 14),
        "ExtrudeCrvAll",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., -3., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 3., 0.]);
            w.enter(r);
            w.app.controller.submit("4").unwrap();
        },
        |c| {
            let mut es = outputs(&doc, c, 2);
            es.sort_by(|a, b| grid(a)[0][1].total_cmp(&grid(b)[0][1]));
            for (e, y) in es.into_iter().zip([-3., 3.]) {
                rectangle(e, [-4., y, 0.], [4., y, 4.]);
            }
        },
    );
}

#[test]
fn unroll() {
    flatten(false);
}
#[test]
fn smash() {
    flatten(true);
}

fn flatten(smash: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("developable");
    let plane = lamynus_core::surface_kernel::plane(
        [-5., -2.4, -1.8],
        [1., 0., 0.],
        [0., 0.8, 0.6],
        10.,
        6.,
        &Limits::default(),
    )
    .unwrap();
    let a = add(&mut doc, Geometry::Surface(plane));
    let (slot, cmd) = if smash {
        (34, "Smash")
    } else {
        (33, "UnrollSrf")
    };
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 2.4, 1.8]);
            w.enter(r);
        },
        |c| {
            let e = outputs(&doc, c, 1)[0];
            let ps = match &e.geometry {
                Geometry::Surface(_) => grid(e),
                Geometry::Mesh(m) => m
                    .vertices
                    .iter()
                    .map(|&p| e.placement.point(p).unwrap())
                    .collect(),
                _ => panic!("unexpected developed shape"),
            };
            let spans: [f64; 3] = std::array::from_fn(|i| {
                ps.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max)
                    - ps.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min)
            });
            near(spans, [10., 6., 0.], 0.001);
        },
    );
}

#[test]
fn rebuild_surface() {
    fit(false);
}
#[test]
fn refit_surface() {
    fit(true);
}

fn fit(refit: bool) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("refit");
    let a = patch(&mut doc);
    let (slot, cmd) = if refit {
        (39, "RefitSrf")
    } else {
        (5, "RebuildSrf")
    };
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let e = &c.document().entities[&a];
            assert_ne!(e.geometry, doc.entities[&a].geometry);
            rectangle(e, [-5., -3., 1.], [5., 3., 1.]);
        },
    );
}

#[test]
fn sweep_one() {
    rail_patch(1, "Sweep1");
}
#[test]
fn sweep_two() {
    rail_patch(2, "Sweep2");
}
#[test]
fn multi_rail() {
    rail_patch(19, "SweepMultiRail");
}
#[test]
fn curve_network() {
    rail_patch(10, "NetworkSrf");
}

#[test]
fn profile_sweep() {
    rail_patch(3, "ProfileSweep");
}
#[test]
fn four_profiles() {
    rail_patch(18, "FourProfileSweep");
}

fn rail_patch(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let mut picks = Vec::new();
    let width = if matches!(slot, 3 | 18) { 2. } else { 4. };
    let rails = if matches!(slot, 1 | 3 | 18) { 1 } else { 2 };
    for &x in &[-width, width][..rails] {
        picks.push((line(&mut doc, [x, -3., 0.], [x, 3., 0.]), [x, 0., 0.]));
    }
    for &y in if slot == 18 {
        &[-3., -1., 1., 3.][..]
    } else {
        &[-3., 3.][..]
    } {
        picks.push((line(&mut doc, [-width, y, 0.], [width, y, 0.]), [0., y, 0.]));
    }
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot - 1),
        cmd,
        |w, r| {
            let mut ids = Vec::new();
            for (i, &(id, p)) in picks.iter().enumerate() {
                if slot == 19 && i == rails {
                    w.enter(r);
                }
                ids.push(id);
                w.pick(r, &ids, ViewId::LookingDown, p);
            }
            w.confirm_beside_dialog(r);
            if matches!(slot, 1 | 2) {
                assert_eq!(w.app.controller.document().entities, doc.entities);
                w.confirm_beside_dialog(r);
            }
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-width, -3., 0.], [width, 3., 0.]),
    );
}

#[test]
fn revolve() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("quarter cylinder");
    let a = line(&mut doc, [3., 0., -2.], [3., 0., 2.]);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 15),
        "Revolve",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [3., 0., 1.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0.; 3]);
            if r == Route::Cmd {
                w.app.controller.submit("w0,0,4").unwrap();
            } else {
                w.click(
                    w.view_point(ViewId::ThroughFinger, [0., 0., 4.]),
                    PointerButton::Primary,
                );
            }
            w.app.controller.submit("90").unwrap();
        },
        |c| {
            let ps = grid(outputs(&doc, c, 1)[0]);
            for &[x, y, z] in &ps {
                assert!(
                    (x.hypot(y) - 3.).abs() < 0.001
                        && x >= -0.001
                        && y >= -0.001
                        && z.abs() <= 2.001,
                    "point {x} {y} {z}"
                );
            }
            for (x, y) in [(3., 0.), (0., 3.)] {
                for z in [-2., 2.] {
                    assert!(ps.iter().any(|p| (p[0] - x).abs() < 0.001
                        && (p[1] - y).abs() < 0.001
                        && (p[2] - z).abs() < 0.001));
                }
            }
        },
    );
}

#[test]
fn split_isocurve() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("split");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 30),
        "SplitSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.app.set_object_snaps_enabled(false);
            for x in [-2., 2.] {
                w.point(r, [x, 1., 0.]);
            }
            w.enter(r);
        },
        |c| {
            let mut es: Vec<_> = c.document().entities.values().collect();
            assert_eq!(es.len(), 3);
            es.sort_by(|a, b| grid(a)[40][0].total_cmp(&grid(b)[40][0]));
            for (e, (x, y)) in es.into_iter().zip([(-5., -2.), (-2., 2.), (2., 5.)]) {
                rectangle(e, [x, -3., 1.], [y, 3., 1.]);
            }
        },
    );
}

#[test]
fn extend_edge() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("extend edge");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 31),
        "ExtendSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [1., 3., 1.]);
            w.app.controller.submit("2").unwrap();
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            rectangle(&c.document().entities[&a], [-5., -3., 1.], [5., 5., 1.]);
        },
    );
}

#[test]
fn soft_surface() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("soft edit surface");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 35),
        "SoftEditSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0., 0., 0.]);
            w.point(r, [0., 1., 0.]);
            w.confirm_beside_dialog(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let ps = grid(&c.document().entities[&a]);
            near(ps[40], [0., 1., 0.], 0.01);
            near(ps[0], [-5., -3., 1.], 0.001);
            near(ps[80], [5., 3., 1.], 0.001);
        },
    );
}

#[test]
fn variable_offset() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("variable offset");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 25),
        "VariableOffsetSrf",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            w.confirm_beside_dialog(r);
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-5., -3., 2.], [5., 3., 2.]),
    );
}

#[test]
fn merge() {
    pair(27, "MergeSrf");
}
#[test]
fn blend_surface() {
    pair(7, "BlendSrf");
}
#[test]
fn match_surface() {
    pair(28, "MatchSrf");
}

fn pair(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let gap = if slot == 27 { 0. } else { 1. };
    let [a, b] = [-4. - gap, gap].map(|x| {
        let plane = lamynus_core::surface_kernel::plane(
            [x, -2., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            4.,
            4.,
            &Limits::default(),
        )
        .unwrap();
        add(&mut doc, Geometry::Surface(plane))
    });
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot - 1),
        cmd,
        |w, r| {
            let dx = if slot == 27 { 3.75 } else { gap };
            w.pick(r, &[a], ViewId::LookingDown, [-dx, 0., 0.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [dx, 0., 0.]);
            if slot != 27 {
                w.confirm_beside_dialog(r);
            }
        },
        |c| match slot {
            27 => {
                assert_eq!(c.document().entities.len(), 1);
                rectangle(
                    c.document().entities.values().next().unwrap(),
                    [-4., -2., 0.],
                    [4., 2., 0.],
                );
            }
            7 => rectangle(outputs(&doc, c, 1)[0], [-1., -2., 0.], [1., 2., 0.]),
            _ => {
                assert_eq!(c.document().entities.len(), 2);
                assert_eq!(c.document().entities[&b], doc.entities[&b]);
                let ps = grid(&c.document().entities[&a]);
                for p in &ps[72..] {
                    near(*p, [1., p[1], 0.], 0.001);
                }
            }
        },
    );
}

#[test]
fn cut_plane() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("cutting plane");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 36),
        "CutPlane",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
            w.enter(r);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [2., -4., 0.]);
            w.point(r, [2., 4., 0.]);
            w.enter(r);
        },
        |c| {
            let ps = grid(outputs(&doc, c, 1)[0]);
            for p in &ps {
                near(*p, [2., p[1], p[2]], 0.001);
            }
            for side in [-1., 1.] {
                assert!(ps.iter().any(|p| p[1] * side >= 3.));
                assert!(ps.iter().any(|p| (p[2] - 1.) * side > 0.));
            }
        },
    );
}

#[test]
fn shrink() {
    trim_edit(true);
}
#[test]
fn untrim() {
    trim_edit(false);
}

fn trim_edit(shrink: bool) {
    use lamynus_core::rhino_semantics::{TrimmedSurface, set_trimmed_surface, trimmed_surface_of};
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("plate with hole");
    let a = patch(&mut doc);
    let e = doc.entities.get_mut(&a).unwrap();
    let Geometry::Surface(underlying) = e.geometry.clone() else {
        unreachable!()
    };
    let trim = TrimmedSurface {
        underlying,
        outer: vec![[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
        inners: vec![vec![[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]]],
        reversed: false,
    };
    let lim = Limits::default();
    set_trimmed_surface(e, &trim, &lim).unwrap();
    let (slot, cmd) = if shrink {
        (10, "ShrinkTrimmedSrf")
    } else {
        (13, "Untrim")
    };
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 2.4, 1.]);
            w.enter(r);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let surface = &c.document().entities[&a];
            let result = trimmed_surface_of(surface, &lim).unwrap();
            if shrink {
                rectangle(surface, [-4.1, -2.46, 1.], [4.1, 2.46, 1.]);
                let reduced = result.expect("shrink must keep all trim loops");
                assert_eq!(reduced.inners.len(), 1);
                for (new, old) in std::iter::once((&reduced.outer, &trim.outer))
                    .chain(reduced.inners.iter().zip(&trim.inners))
                {
                    assert_eq!(new.len(), old.len());
                    for &[s, t] in old {
                        assert!(new.iter().any(|&[u, v]| (0.09 + u * 0.82 - s).abs() < 1e-6
                            && (0.09 + v * 0.82 - t).abs() < 1e-6));
                    }
                }
            } else {
                rectangle(surface, [-5., -3., 1.], [5., 3., 1.]);
                assert!(result.is_none());
            }
        },
    );
}

#[test]
fn drape() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("drape");
    let a = patch(&mut doc);
    exercise_with_setup(
        &fixture,
        &doc,
        (1, "Surface", 28),
        "Drape",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., 3., 1.]);
        },
        |w, r| {
            w.app.set_object_snaps_enabled(false);
            w.point(r, [-4., -2., 0.]);
            w.point(r, [4., 2., 0.]);
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-4., -2., 1.], [4., 2., 1.]),
    );
}

#[test]
fn heightfield() {
    let fixture = Fixture::new();
    let image = fixture.dir.join("white.pgm");
    fs::write(&image, b"P5\n4 2\n255\n\xff\xff\xff\xff\xff\xff\xff\xff").unwrap();
    let doc = Document::with_template_tolerance("image aspect");
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 29),
        "Heightfield",
        |w, r| {
            w.app
                .controller
                .submit(&format!("File={}", image.display()))
                .unwrap();
            w.point(r, [-4., -2., 0.]);
            w.app.controller.submit("8").unwrap();
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-4., -2., 1.], [4., 2., 1.]),
    );
}

#[test]
fn fin() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("fin");
    let b = patch(&mut doc);
    let a = line(&mut doc, [-3., 0., 1.], [3., 0., 1.]);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 32),
        "ExtrudeCrvNormal",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [-3., 0., 1.]);
            assert!(
                w.app.controller.prompt_text().contains("Select surface"),
                "{r:?} {}",
                w.note()
            );
            w.pick(r, &[a, b], ViewId::LookingDown, [0., 3., 1.]);
            assert!(
                w.app.controller.prompt_text().contains("Pick a location"),
                "{r:?} {} {:?}",
                w.note(),
                w.app.controller.selected()
            );
            w.app.set_object_snaps_enabled(false);
            if r == Route::Cmd {
                w.point(r, [2., 0., 1.]);
            } else {
                let at = w.view_point(ViewId::ThroughFinger, [2., 0., 1.]);
                w.click(at, PointerButton::Primary);
            }
            assert!(
                w.app.controller.prompt_text().contains("Height"),
                "{r:?} {}",
                w.note()
            );
            w.app.controller.submit("2").unwrap();
            w.confirm_beside_dialog(r);
        },
        |c| rectangle(outputs(&doc, c, 1)[0], [-3., 0., 1.], [3., 0., 3.]),
    );
}

#[test]
fn rail_revolve() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("round rail");
    let a = line(&mut doc, [3., 0., 0.], [3., 0., 4.]);
    let b = add(
        &mut doc,
        Geometry::Curve(Curve::Circle {
            center: [0.; 3],
            x: [1., 0., 0.],
            y: [0., 1., 0.],
            radius: 3.,
            domain: [0., std::f64::consts::TAU],
            angle_domain: None,
        }),
    );
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 16),
        "RailRevolve",
        |w, r| {
            w.pick(r, &[a], ViewId::ThroughFinger, [3., 0., 3.]);
            w.pick(r, &[a, b], ViewId::LookingDown, [-3., 0., 0.]);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0.; 3]);
            if r == Route::Cmd {
                w.point(r, [0., 0., 4.]);
            } else {
                w.click(
                    w.view_point(ViewId::ThroughFinger, [0., 0., 4.]),
                    PointerButton::Primary,
                );
            }
        },
        |c| {
            let ps = grid(outputs(&doc, c, 1)[0]);
            for &[x, y, z] in &ps {
                assert!((x.hypot(y) - 3.).abs() < 0.001 && (-0.001..=4.001).contains(&z));
            }
            for z in [0., 4.] {
                for (x, y) in [(3., 0.), (-3., 0.), (0., 3.), (0., -3.)] {
                    assert!(ps.iter().any(|p| (p[0] - x).abs() < 0.001
                        && (p[1] - y).abs() < 0.001
                        && (p[2] - z).abs() < 0.001));
                }
            }
        },
    );
}

#[test]
fn seam() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("seam");
    let s = lamynus_core::surface_kernel::cylinder(
        [0., 0., -2.],
        [1., 0., 0.],
        [0., 1., 0.],
        3.,
        4.,
        &Limits::default(),
    )
    .unwrap();
    let a = add(&mut doc, Geometry::Surface(s));
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 37),
        "SrfSeam",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [3., 0., 0.]);
            if w.app.controller.addon_collects_objects() {
                w.enter(r);
            }
            w.app.set_object_snaps_enabled(false);
            w.point(r, [-3., 0., 0.]);
        },
        |c| {
            assert_eq!(c.document().entities.len(), 1);
            let ps = grid(&c.document().entities[&a]);
            for &[x, y, z] in &ps {
                assert!((x.hypot(y) - 3.).abs() < 0.001 && z.abs() <= 2.001);
            }
            near(ps[0], [-3., 0., -2.], 0.001);
            near(ps[80], [-3., 0., 2.], 0.001);
        },
    );
}

#[test]
fn tangent() {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance("edge direction");
    let a = patch(&mut doc);
    exercise(
        &fixture,
        &doc,
        (1, "Surface", 38),
        "SetSrfTangent",
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [0., -3., 1.]);
            w.app.set_object_snaps_enabled(false);
            w.point(r, [0.; 3]);
            w.point(r, [1., 2., 0.]);
        },
        |c| {
            let ps = grid(&c.document().entities[&a]);
            near(ps[0], [-5., -3., 1.], 0.001);
            near(ps[72], [5., -3., 1.], 0.001);
            let dx = ps[1][0] - ps[0][0];
            let dy = ps[1][1] - ps[0][1];
            assert!(dx > 0. && (2. * dx - dy).abs() < 0.001, "{dx} {dy}");
        },
    );
}

#[test]
fn fillet() {
    corner(21, "FilletSrf");
}
#[test]
fn chamfer() {
    corner(23, "ChamferSrf");
}
#[test]
fn variable_fillet() {
    corner(22, "VariableFilletSrf");
}
#[test]
fn variable_blend() {
    corner(8, "VariableBlendSrf");
}
#[test]
fn variable_chamfer() {
    corner(24, "VariableChamferSrf");
}

fn corner(slot: usize, cmd: &str) {
    let fixture = Fixture::new();
    let mut doc = Document::with_template_tolerance(cmd);
    let [a, b] = [[1., 0., 0.], [0., 0., 1.]].map(|d| {
        let s = lamynus_core::surface_kernel::plane(
            [0., -4., 0.],
            d,
            [0., 1., 0.],
            6.,
            8.,
            &Limits::default(),
        )
        .unwrap();
        add(&mut doc, Geometry::Surface(s))
    });
    exercise(
        &fixture,
        &doc,
        (1, "Surface", slot - 1),
        cmd,
        |w, r| {
            w.pick(r, &[a], ViewId::LookingDown, [6., 0., 0.]);
            w.pick(r, &[a, b], ViewId::ThroughFinger, [0., 0., 3.]);
            if slot == 24 {
                let state = &w.app.controller.addon_session().unwrap().reply.state;
                let second: Point3 = serde_json::from_value(state["second"][1].clone()).unwrap();
                near(second, [0., 0., 3.], 0.001);
            }
            if matches!(slot, 8 | 22 | 24) {
                w.confirm_beside_dialog(r);
            }
        },
        |c| {
            assert_eq!(c.document().entities.len(), 3);
            let ps = grid(
                c.document()
                    .entities
                    .values()
                    .find(|e| e.id != a && e.id != b)
                    .unwrap(),
            );
            for &[x, y, z] in &ps {
                assert!(
                    x >= -0.001 && z >= -0.001 && y.abs() <= 4.001,
                    "{x} {y} {z}"
                );
                if matches!(slot, 23 | 24) {
                    assert!((x + z - 1.).abs() < 0.001, "{x} {y} {z}");
                }
                if slot == 21 {
                    assert!(((x - 1.).hypot(z - 1.) - 1.).abs() < 0.001, "{x} {y} {z}");
                }
            }
            let mut contacts: Vec<_> = ps
                .iter()
                .filter(|p| p[2].abs() < 0.001)
                .map(|p| p[0])
                .collect();
            contacts.sort_by(f64::total_cmp);
            assert!(contacts.len() >= 9, "{:?}", [ps[0], ps[8], ps[72], ps[80]]);
            let end = if matches!(slot, 8 | 22) { 2. } else { 1. };
            assert!(
                (contacts[0] - 1.).abs() < 0.001 && (contacts.last().unwrap() - end).abs() < 0.001,
                "{contacts:?}"
            );
            for y in [-4., 4.] {
                assert!(
                    ps.iter()
                        .any(|p| p[0].abs() < 0.001 && (p[1] - y).abs() < 0.001 && p[2] > 0.999)
                );
            }
        },
    );
}
