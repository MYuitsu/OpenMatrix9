// SPDX-License-Identifier: LGPL-2.1-or-later
//! The gem body must be convertible to one editable OCCT solid without changing its boundary.
use lamynus_core::budget::Limits;
use lamynus_core::gem::{CustomGemParams, GemCut, GemShape, GemSpec, build_mesh};
use lamynus_kernel::brep::source_volume;
use lamynus_kernel::gem::gem_brep;

#[test]
fn catalog_face_wires_cover_the_mesh_and_the_editable_body() {
    use lamynus_core::gem::{GemLibrary,gem_surface_wires,gem_tessellation_edge};
    for asset in GemLibrary::canonical().assets() {
        let spec = asset.spec_for(&asset.sizes[asset.sizes.len()/2]).unwrap();
        let gem = build_mesh(&spec).expect(&asset.key);
        let mesh = &gem.mesh;
        let tris: Vec<_> = mesh.faces.iter().enumerate().flat_map(|(i,f)|
            f[1..].windows(2).map(move |p| ([f[0],p[0],p[1]],i as u32))).collect();
        let wires=gem_surface_wires(&mesh.vertices,&tris,spec.cut).expect(&asset.key);
        assert!(!wires.guides.is_empty(), "{}",asset.key);
        let body=gem_brep(&gem,&Limits::default()).expect(&asset.key);
        let native=body.display();
        if matches!(spec.cut,GemCut::Pearl|GemCut::Cabochon) {
            let native_tris: Vec<_>=native.triangles.iter().map(|&[a,b,c,f]|([a,b,c],f)).collect();
            let display=gem_surface_wires(&native.points,&native_tris,spec.cut).expect(&asset.key);
            assert!(!display.guides.is_empty() && display.guides.len()<native.segments.len(),"{}",asset.key);
            if spec.cut==GemCut::Pearl {assert!(wires.boundaries.is_empty());}
        } else {
            let top=mesh.vertices.iter().map(|p|p[2]).fold(f64::NEG_INFINITY,f64::max);
            let mut incidences=std::collections::BTreeMap::new();
            for face in &mesh.faces {
                if !face.iter().all(|&i|mesh.vertices[i as usize][2]==top) {continue;}
                for (&a,&b) in face.iter().zip(face.iter().cycle().skip(1)) {
                    *incidences.entry((a.min(b),a.max(b))).or_insert(0)+=1;
                }
            }
            for (&(a,b),&count) in &incidences {
                assert_eq!(gem_tessellation_edge(mesh,a,b),count==2,"{} {a}-{b}",asset.key);
            }
            let topology: std::collections::BTreeSet<_>=native.segments.iter()
                .filter(|s|s[..2].iter().all(|&i|(native.points[i as usize][2]-top).abs()<1e-7))
                .map(|s|s[2]).collect();
            assert_eq!(topology.len(),incidences.values().filter(|&&c|c==1).count(),"{}",asset.key);
        }
    }
}

#[test]
fn oval_diamond_has_one_planar_table_in_the_editable_solid() {
    // The standard oval uses an eight-corner brilliant table. Other
    // station counts explicitly select the polygonal custom variant.
    for (station_count, table_corners) in [(4,4), (16,8), (128,128)] {
        let mut spec = GemSpec::oval(6., 3., 2.).unwrap();
        spec.facet_count = station_count;
        check_oval_table(&spec, table_corners);
    }
}

#[test]
#[ignore = "Full OCCT sweep of both size axes in Gem Loader"]
fn every_loader_preset_sews_to_the_authored_volume() {
    let lib = lamynus_core::gem::GemLibrary::canonical();
    let limits = Limits::default();
    let mut count = 0;
    for cut in GemCut::ALL {
        for &shape in cut.loader_shapes() {
            let asset = lib.asset(shape, cut).unwrap();
            for diagonal in [false,true] {
                if diagonal && !asset.has_corner_to_corner_sizes() { continue; }
                for size in asset.sizes_for_axis(diagonal) {
                    let spec = asset.spec_for(size).unwrap();
                    let gem = build_mesh(&spec).unwrap();
                    let body = gem_brep(&gem,&limits).unwrap_or_else(|e|panic!("{spec:?}: {e:?}"));
                    let volume = source_volume(&body,&limits).unwrap();
                    assert!((volume-gem.volume_mm3).abs() < 1e-6 * gem.volume_mm3.max(1.),"{spec:?}");
                    if let Some(facets) = gem.authored_faces() {
                        assert_eq!(body.display().faces.len(), facets.len(), "{spec:?}");
                    }
                    count += 1;
                }
            }
        }
    }
    println!("Verified {count} loader presets");
}

fn check_oval_table(spec: &GemSpec, station_count: usize) {
    let limits = Limits::default();
    let gem = build_mesh(spec).unwrap();
    let top = spec.girdle_mm * 0.5 + spec.crown_height_mm;
    let facets = gem.authored_faces().unwrap();
    let table: Vec<_> = facets.iter().filter(|face| {
        face.iter().all(|&i| gem.mesh.vertices[i as usize][2] == top)
    }).collect();
    assert_eq!(table.len(), 1);
    assert_eq!(table[0].len(), station_count);
    let body = gem_brep(&gem, &limits).unwrap();
    let display = body.display();
    let table_edges: std::collections::BTreeSet<_> = display.segments.iter()
        .filter(|&&[a, b, _]| [a, b].iter().all(|&i| (display.points[i as usize][2] - top).abs() < 1e-7))
        .map(|segment| segment[2]).collect();
    assert_eq!(table_edges.len(), table[0].len());
    assert_eq!(display.faces.len(), facets.len());
    assert!((source_volume(&body, &limits).unwrap() - gem.volume_mm3).abs() < 1e-6);
}

#[test]
fn round_diamond_table_has_only_its_eight_boundary_edges() {
    let limits = Limits::default();
    for diameter in [1.0, 3.10, 11.20] {
        let spec = GemSpec::round(diameter, diameter * 0.62234).unwrap();
        let gem = build_mesh(&spec).unwrap();
        let facets = gem.authored_faces().unwrap();
        let mut portable_edges = std::collections::BTreeSet::new();
        for face in gem.mesh.faces.iter().take(6) {
            for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
                if !lamynus_core::gem::round_table_tessellation_edge(&gem.mesh, a, b) {
                    portable_edges.insert([a.min(b), a.max(b)]);
                }
            }
        }
        assert_eq!(portable_edges.len(), 8);
        let body = gem_brep(&gem, &limits).unwrap();
        let display = body.display();
        assert_eq!(display.faces.len(), facets.len());
        let height = spec.girdle_mm * 0.5 + spec.crown_height_mm;
        let table_edges: std::collections::BTreeSet<_> = display.segments.iter().filter_map(|&[a, b, edge]| {
            let on_table = |i| (display.points[i as usize][2] - height).abs() < 1e-7;
            (on_table(a) && on_table(b)).then_some(edge)
        }).collect();
        assert_eq!(table_edges.len(), 8, "only the octagonal boundary at Ø{diameter} mm");
        assert_eq!(lamynus_kernel::brep::inspect_source(body.source(), &limits).unwrap()[0], facets.len() as u64);
    }
}

fn specs() -> Vec<(&'static str, GemSpec)> {
    vec![
        ("round diamond", GemSpec::round(6.5, 3.95).expect("round")),
        ("oval diamond", GemSpec::oval(8.0, 6.0, 4.2).expect("oval")),
        (
            "emerald",
            GemSpec::emerald(9.0, 7.0, 1.5, 4.5, 0.2).expect("emerald"),
        ),
        (
            "baguette",
            GemSpec::baguette(7.0, 3.5, 0.4, 2.8, 0.15).expect("baguette"),
        ),
        (
            "heart",
            GemSpec::from_outer_dimensions(GemShape::Heart, GemCut::Diamond, 7.0, 7.0, 3.5)
                .expect("heart"),
        ),
        (
            "trillion",
            GemSpec::from_outer_dimensions(GemShape::Trillion, GemCut::Diamond, 7.0, 7.0, 3.0)
                .expect("trillion"),
        ),
        (
            "cabochon",
            GemSpec::from_outer_dimensions(GemShape::Oval, GemCut::Cabochon, 10.0, 8.0, 5.0)
                .expect("cabochon"),
        ),
        (
            "custom profile",
            GemSpec::from_profile(
                &[
                    [3.0, 0.0],
                    [2.12, 2.12],
                    [0.0, 3.0],
                    [-2.12, 2.12],
                    [-3.0, 0.0],
                    [-2.12, -2.12],
                    [0.0, -3.0],
                    [2.12, -2.12],
                ],
                GemCut::Diamond,
                &CustomGemParams::default(),
            )
            .expect("profile"),
        ),
    ]
}

#[test]
fn dust_marquire_has_a_single_hexagonal_table_face() {
    let library = lamynus_core::gem::GemLibrary::canonical();
    let asset = library.asset(GemShape::DustMarquire, GemCut::Diamond).unwrap();
    let spec = asset.spec_for(&asset.sizes[0]).unwrap();
    let gem = build_mesh(&spec).unwrap();
    let limits = Limits::default();
    let body = gem_brep(&gem, &limits).unwrap();
    assert_eq!(body.display().faces.len(), 25);
    let height = spec.girdle_mm * 0.5 + spec.crown_height_mm;
    let display = body.display();
    let table_edges: std::collections::BTreeSet<_> = display.segments.iter().filter_map(|&[a,b,edge]| {
        let on_table = |i| (display.points[i as usize][2] - height).abs() < 1e-7;
        (on_table(a) && on_table(b)).then_some(edge)
    }).collect();
    assert_eq!(table_edges.len(), 6);
    assert!((source_volume(&body, &limits).unwrap() - gem.volume_mm3).abs() < 1e-6);
}

#[test]
fn every_gem_cut_becomes_one_closed_editable_solid() {
    let limits = Limits::default();
    for (name, spec) in specs() {
        let gem = build_mesh(&spec).expect(name);
        assert!(gem.closed, "{name}: source mesh is closed");
        let brep = gem_brep(&gem, &limits).expect(name);
        brep.validate(&limits).expect("admitted B-Rep");
        let volume = source_volume(&brep, &limits).expect("source volume");
        let relative = (volume - gem.volume_mm3).abs() / gem.volume_mm3;
        assert!(
            relative < 1.0e-6,
            "{name}: B-Rep volume {volume} differs from mesh {} by {relative}",
            gem.volume_mm3
        );
        assert!(
            !brep.display().faces.is_empty(),
            "{name}: the B-Rep keeps the authored facets as faces"
        );
        assert!(
            brep.source().contains("CASCADE Topology"),
            "{name}: canonical OCCT source"
        );
    }
}

#[test]
fn an_open_mesh_is_refused_instead_of_being_sealed() {
    let limits = Limits::default();
    let spec = GemSpec::round(6.5, 3.95).expect("round");
    let mut gem = build_mesh(&spec).expect("mesh");
    gem.mesh.faces.pop();
    let error = gem_brep(&gem, &limits).expect_err("an open gem is not a solid");
    let text = error.to_string();
    assert!(
        text.contains("not closed") || text.contains("open") || text.contains("shell"),
        "unexpected refusal: {text}"
    );
    assert!(
        gem_brep(&gem, &limits).is_err(),
        "refusal is stable, never a repaired fake solid"
    );
}
