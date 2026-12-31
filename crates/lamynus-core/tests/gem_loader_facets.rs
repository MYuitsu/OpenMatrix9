// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::gem::*;
use std::collections::BTreeSet;

fn edges(faces: &[Vec<u32>]) -> BTreeSet<(u32, u32)> {
    faces
        .iter()
        .flat_map(|f| {
            f.iter()
                .zip(f.iter().cycle().skip(1))
                .map(|(&a, &b)| (a.min(b), a.max(b)))
        })
        .collect()
}

#[test]
fn rotated_triangles_preserve_only_facet_boundaries() {
    let library = GemLibrary::canonical();
    for &shape in GemCut::Diamond.loader_shapes() {
        let a = library.asset(shape, GemCut::Diamond).unwrap();
        let g = build_mesh(&a.spec_for(&a.sizes_for_axis(false)[0]).unwrap()).unwrap();
        let expected = edges(g.authored_faces().unwrap());
        let mut mesh = g.mesh;
        for [x, y, z] in &mut mesh.vertices {
            (*x, *y, *z) = (4. + *x, 8. + 0.6 * *y - 0.8 * *z, 3. + 0.8 * *y + 0.6 * *z);
        }
        mesh.faces = mesh
            .faces
            .iter()
            .flat_map(|f| f[1..].windows(2).map(|e| vec![f[0], e[0], e[1]]))
            .collect();
        let mut wire: Vec<_> = edges(&mesh.faces)
            .into_iter()
            .map(|(a, b)| [a, b])
            .collect();
        filter_triangle_wires(&mesh, &mut wire);
        assert_eq!(
            wire.into_iter()
                .map(|[a, b]| (a, b))
                .collect::<BTreeSet<_>>(),
            expected,
            "{shape:?}"
        );
    }
}

#[test]
fn step_and_brilliant_cuts_have_distinct_tiers() {
    use GemShape::*;
    let lib = GemLibrary::canonical();
    for (shape, upper, lower) in [
        (Princess, 17, 44),
        (Radiant, 33, 56),
        (Baguette, 13, 12),
        (Emerald, 25, 24),
    ] {
        let a = lib.asset(shape, GemCut::Diamond).unwrap();
        let s = a.spec_for(&a.sizes_for_axis(false)[0]).unwrap();
        let gem = build_mesh(&s).unwrap();
        let faces = gem.authored_faces().unwrap();
        let n = faces
            .iter()
            .filter(|face| face.iter().all(|&i| gem.mesh.vertices[i as usize][2] > 0.))
            .count();
        assert_eq!(n, upper);
        assert_eq!(faces.len() - girdle_outline(&s).unwrap().len() - n, lower);
        assert!(pavilion_facet(&s, lower - 1).is_ok());
        assert!(pavilion_facet(&s, lower).is_err());
    }
}

#[test]
fn loader_mesh_wires_and_references_agree() {
    let library = GemLibrary::canonical();
    for cut in GemCut::ALL {
        for &shape in cut.loader_shapes() {
            let asset = library.asset(shape, cut).unwrap();
            for diagonal in [false, true] {
                if diagonal && !asset.has_corner_to_corner_sizes() {
                    continue;
                }
                for size in asset.sizes_for_axis(diagonal) {
                    let s = asset.spec_for(size).unwrap();
                    let g = build_mesh(&s).unwrap();
                    let loops = g.authored_faces().unwrap_or(&g.mesh.faces);
                    for face in loops {
                        let p: Vec<_> = face.iter().map(|&i| g.mesh.vertices[i as usize]).collect();
                        let area: f64 = p
                            .iter()
                            .zip(p.iter().cycle().skip(1))
                            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
                            .sum();
                        if p.iter().all(|q| q[2] > 0.) {
                            assert!(area > 0., "folded crown {shape:?} {p:?}");
                        }
                        if p.iter().all(|q| q[2] < 0.) {
                            assert!(area < 0., "folded base {shape:?} {p:?}");
                        }
                    }
                    let mut wires = edges(&g.mesh.faces);
                    wires.retain(|&(a, b)| !gem_tessellation_edge(&g.mesh, a, b));
                    assert_eq!(edges(loops), wires, "{s:?}");
                    assert_eq!(g.mesh.vertices.len() + loops.len(), wires.len() + 2);
                    assert!(g.closed && g.volume_mm3 > 0.);
                    if matches!(cut, GemCut::Cabochon | GemCut::Pearl) {
                        continue;
                    }
                    for reference in [crown_facet(&s, 0), pavilion_facet(&s, 0)] {
                        let f = reference.unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
                        assert!(f.normal.iter().all(|x| x.is_finite()));
                        assert!(
                            f.points
                                .iter()
                                .enumerate()
                                .all(|(i, p)| !f.points[..i].contains(p))
                        );
                    }
                }
            }
        }
    }
}
