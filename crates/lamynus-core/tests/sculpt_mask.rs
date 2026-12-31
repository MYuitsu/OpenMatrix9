// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::{
    geometry::Mesh,
    sculpt_mask::{Filter::*, decode, encode},
};

fn two_islands() -> Mesh {
    let mut vertices = Vec::new();
    for z in [0., 0.001] {
        vertices.extend([[0., 0., z], [1., 0., z], [1., 1., z], [0., 1., z]]);
    }
    Mesh {
        vertices,
        faces: vec![vec![0, 1, 2, 3], vec![4, 5, 6, 7]],
        colors: vec![],
        normals: vec![],
        corner_uvs: vec![],
    }
}

#[test]
fn islands_require_polygon_edges_and_do_not_bridge_hidden_faces() {
    use lamynus_core::{geometry::Transform, sculpt_face_sets::SplitBy::*};
    let mut m = two_islands();
    m.faces = vec![
        vec![0, 1, 2, 3],
        vec![3, 2, 6, 7],
        vec![7, 6, 5, 4],
        vec![0, 2, 5], // Two corners of the quad, but only its diagonal.
    ];
    let t = Transform::identity();
    assert_eq!(Islands.regions(&m, t, &[0, 1, 2, 3]).unwrap(), [1, 1, 1, 2]);
    assert_eq!(Islands.regions(&m, t, &[0, 2, 3]).unwrap(), [1, 2, 3]);
    assert_eq!(
        Angle { degrees: 89 }.regions(&m, t, &[0, 1, 2]).unwrap(),
        [1, 2, 3]
    );
    assert_eq!(
        Angle { degrees: 90 }.regions(&m, t, &[0, 1, 2]).unwrap(),
        [1, 1, 1]
    );
    assert!(Islands.regions(&m, t, &[0, 0]).is_err());
    assert!(Islands.regions(&m, t, &[4]).is_err());
    assert!(Angle { degrees: 181 }.regions(&m, t, &[0]).is_err());
    assert!(Islands.regions(&m, t, &[]).unwrap().is_empty());
}

#[test]
fn angle_uses_world_geometry_not_shading_normals_and_includes_threshold() {
    use lamynus_core::{geometry::Transform, sculpt_face_sets::SplitBy::Angle};
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2, 3], vec![3, 2, 4]];
    m.vertices[4] = [0., 2., 1.];
    m.normals = vec![[0., 0., 1.]; m.vertices.len()];
    let angle = |degrees, t| Angle { degrees }.regions(&m, t, &[0, 1]).unwrap();
    assert_eq!(angle(44, Transform::identity()), [1, 2]);
    assert_eq!(
        angle(45, Transform::translation([1e20, 1e20, 1e20])),
        [1, 1]
    );
    assert_eq!(angle(30, Transform::scale([1., 1., 0.5]).unwrap()), [1, 1]);
    assert_eq!(angle(45, Transform::scale([1., 1., 2.]).unwrap()), [1, 2]);
    m.vertices[4][2] = 0.;
    let t = Transform::identity();
    assert_eq!(
        Angle { degrees: 0 }.regions(&m, t, &[0, 1]).unwrap(),
        [1, 1]
    );
    m.faces[1].reverse();
    assert_eq!(
        Angle { degrees: 179 }.regions(&m, t, &[0, 1]).unwrap(),
        [1, 2]
    );
    assert_eq!(
        Angle { degrees: 180 }.regions(&m, t, &[0, 1]).unwrap(),
        [1, 1]
    );
}

#[test]
fn ambiguous_edges_and_zero_area_faces_have_no_unique_angle() {
    use lamynus_core::{geometry::Transform, sculpt_face_sets::SplitBy::*};
    let t = Transform::identity();
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2], vec![1, 0, 4], vec![1, 0, 7]];
    let angle = Angle { degrees: 180 };
    assert_eq!(Islands.regions(&m, t, &[0, 1, 2]).unwrap(), [1, 1, 1]);
    assert_eq!(angle.regions(&m, t, &[0, 1, 2]).unwrap(), [1, 2, 3]);
    assert_eq!(angle.regions(&m, t, &[0, 2]).unwrap(), [1, 2]);
    m.faces.pop();
    m.vertices[4] = [0.5, 0., 0.];
    assert_eq!(angle.regions(&m, t, &[0, 1]).unwrap(), [1, 2]);
    m.faces[0][0] = 8;
    assert!(angle.regions(&m, t, &[0, 1]).is_err());
}

#[test]
fn uv_compares_both_endpoints_by_vertex_with_no_wrapping() {
    use lamynus_core::{geometry::Transform, sculpt_face_sets::SplitBy::Uv};
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2, 3], vec![3, 2, 6], vec![3, 6, 7]];
    let split = |m: &Mesh| Uv.regions(m, Transform::identity(), &[0, 1, 2]);
    assert!(split(&m).is_err());
    m.corner_uvs = vec![
        [0., 0.],
        [1., 0.],
        [1., 1.],
        [0., 1.],
        [0., 1.],
        [1., 1.],
        [1., 2.],
        [0., 1.],
        [1., 2.],
        [0., 2.],
    ];
    assert_eq!(split(&m).unwrap(), [1, 1, 1]);
    m.corner_uvs[5][0] += 0.0000005;
    assert_eq!(split(&m).unwrap(), [1, 1, 1]);
    m.corner_uvs[5][0] += 1.;
    assert_eq!(split(&m).unwrap(), [1, 2, 2]);
    m.corner_uvs[5] = [1., 1.];
    m.corner_uvs[4][1] += 0.000002;
    assert_eq!(split(&m).unwrap(), [1, 2, 3]);
    m.corner_uvs[4][1] = f64::NAN;
    assert!(split(&m).is_err());
    m.corner_uvs.clear();
    m.corner_uvs.push([0., 1.]);
    assert!(split(&m).is_err());
}

#[test]
fn same_label_respects_disconnected_parts_and_nonmanifold_incidence() {
    use lamynus_core::{geometry::Transform, sculpt_face_sets::SplitBy::*};
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2], vec![1, 0, 4], vec![1, 0, 7], vec![4, 5, 6]];
    let t = Transform::identity();
    for by in [Existing, Material] {
        let split = |values: &[u32]| by.regions_with_labels(&m, t, &[0, 1, 2, 3], values);
        assert_eq!(split(&[0, 1, 0, 0]).unwrap(), [1, 2, 1, 3]);
        assert_eq!(split(&[2, 2, 2, 2]).unwrap(), [1, 1, 1, 2]);
        assert!(split(&[0, 1, 0]).is_err());
        assert!(by.regions(&m, t, &[0]).is_err());
    }
}

#[test]
fn face_material_slots_follow_topology_and_reject_corrupt_indices() {
    use lamynus_core::{identity::MaterialId, sculpt_face_sets::materials};
    let mut m = two_islands();
    let slots = [Some(MaterialId::new()), None];
    let mut record = materials::encode(&m, &slots).unwrap();
    m.vertices[0][1] += 0.2;
    assert_eq!(materials::decode(&m, &record).unwrap(), slots);
    m.faces.swap(0, 1);
    assert!(materials::decode(&m, &record).is_err());
    m.faces.swap(0, 1);
    record.version += 1;
    assert!(materials::decode(&m, &record).is_err());
    record.version -= 1;
    record.payload = record
        .payload
        .replace("0000000100000000", "0000000200000000");
    assert!(materials::decode(&m, &record).is_err());
    assert!(materials::encode(&m, &slots[..1]).is_err());
}

#[test]
fn edge_splits_compare_weights_inclusively_and_keep_channels_separate() {
    use lamynus_core::sculpt_face_sets::{
        SplitBy,
        edges::{Kind::*, Marks},
    };
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2, 3], vec![3, 2, 6, 7], vec![7, 6, 5, 4]];
    let mut marks = Marks::default();
    let split = |marks: &Marks, kind, cutoff| {
        SplitBy::Marked { kind, cutoff }.regions_with_marks(&m, &[0, 1, 2], marks)
    };
    assert!(split(&marks, Sharp, 1).is_err());
    assert!(marks.set([3, 2], Sharp, 1).unwrap());
    assert_eq!(marks.weight([2, 3], Sharp), 100);
    assert!(!marks.set([2, 3], Sharp, 100).unwrap());
    assert!(marks.set([6, 7], Crease, 50).unwrap());
    marks.set([3, 2], Bevel, 49).unwrap();
    marks.set([7, 6], Bevel, 100).unwrap();
    assert_eq!(split(&marks, Sharp, 1).unwrap(), [1, 2, 2]);
    assert_eq!(split(&marks, Crease, 50).unwrap(), [1, 1, 2]);
    assert_eq!(split(&marks, Crease, 51).unwrap(), [1, 1, 1]);
    assert_eq!(split(&marks, Bevel, 49).unwrap(), [1, 2, 3]);
    assert_eq!(split(&marks, Bevel, 50).unwrap(), [1, 1, 2]);
    assert_eq!(split(&marks, Bevel, 100).unwrap(), [1, 1, 2]);
    assert!(split(&marks, Bevel, 0).is_err());
    assert!(split(&marks, Bevel, 101).is_err());
    assert_eq!(marks.clear(Bevel), 2);
    assert_eq!(marks.clear(Bevel), 0);
    assert!(split(&marks, Bevel, 1).is_err());
    assert_eq!(split(&marks, Sharp, 1).unwrap(), [1, 2, 2]);
    assert_eq!(split(&marks, Crease, 50).unwrap(), [1, 1, 2]);
    assert!(marks.set([1, 1], Crease, 20).is_err());
    assert!(marks.set([1, 2], Crease, 101).is_err());
}

#[test]
fn mark_borders_rejects_diagonals_and_protects_hidden_and_nonmanifold_edges() {
    use lamynus_core::sculpt_face_sets::{
        FaceSets, SplitBy,
        edges::{Kind::*, Marks},
    };
    let mut m = two_islands();
    m.faces = vec![
        vec![0, 1, 2, 3],
        vec![1, 0, 4],
        vec![0, 1, 7],
        vec![3, 2, 6],
    ];
    let mut sets = FaceSets {
        ids: vec![1, 2, 3, 1],
        hidden: [3].into_iter().collect(),
    };
    let mut marks = Marks::default();
    assert_eq!(marks.mark_borders(&m, &sets, Sharp, 100).unwrap(), 0);
    sets.hidden.clear();
    assert_eq!(marks.mark_borders(&m, &sets, Sharp, 100).unwrap(), 1);
    assert_eq!(marks.mark_borders(&m, &sets, Sharp, 100).unwrap(), 0);
    assert_eq!(marks.weight([2, 3], Sharp), 0);
    assert_eq!(marks.weight([0, 3], Sharp), 0);
    let cut = SplitBy::Marked {
        kind: Sharp,
        cutoff: 1,
    };
    assert_eq!(
        cut.regions_with_marks(&m, &[0, 1, 2, 3], &marks).unwrap(),
        [1, 2, 3, 1]
    );
    marks.set([0, 2], Sharp, 100).unwrap();
    assert!(marks.encode(&m).is_err());
}

#[test]
fn sparse_edge_records_track_topology_and_reject_malformed_data() {
    use lamynus_core::sculpt_face_sets::edges::{Kind::*, Marks};
    let mut m = two_islands();
    let mut marks = Marks::default();
    marks.set([2, 1], Sharp, 100).unwrap();
    marks.set([1, 2], Crease, 50).unwrap();
    marks.set([5, 6], Bevel, 75).unwrap();
    let mut ext = marks.encode(&m).unwrap();
    m.vertices[2][1] += 0.125;
    assert_eq!(Marks::decode(&m, &ext).unwrap(), marks);
    m.faces[0].reverse();
    assert!(Marks::decode(&m, &ext).is_err());
    m.faces[0].reverse();
    for invalid in [
        "0",
        "0000000100000002ff0000",
        "0000000100000002006500",
        "0000000000000002640000",
        "00000001000000026400000000000100000002640000",
    ] {
        let mut value: serde_json::Value = serde_json::from_str(&ext.payload).unwrap();
        value["edges"] = invalid.into();
        let mut bad = ext.clone();
        bad.payload = value.to_string();
        assert!(Marks::decode(&m, &bad).is_err());
    }
    ext.version += 1;
    assert!(Marks::decode(&m, &ext).is_err());
}

#[test]
fn boundary_and_signed_curvature_distinguish_ridge_and_recess() {
    let mut mesh = two_islands();
    mesh.vertices.truncate(4);
    mesh.vertices.push([0.5, 0.5, 0.4]);
    mesh.faces = vec![vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4]];
    let mut weights = [0; 5];
    Boundary.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [255, 255, 255, 255, 0]);
    Grow.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [255; 5]);
    Cavities.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights[4], 0);
    Ridges.apply(&mesh, &mut weights).unwrap();
    let peak = weights[4];
    assert!(peak > 220);
    mesh.vertices[4][2] *= -1.;
    Cavities.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights[4], peak);
    Ridges.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights[4], 0);
    mesh.faces.push(vec![3, 2, 1, 0]);
    assert!(Boundary.apply(&mesh, &mut weights).is_err());
}

#[test]
fn filters_move_one_edge_at_a_time_and_respect_islands() {
    let mesh = two_islands();
    let mut weights = [255, 0, 0, 0, 0, 0, 0, 0];
    Grow.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [255, 255, 0, 255, 0, 0, 0, 0]);
    Shrink.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [255, 0, 0, 0, 0, 0, 0, 0]);
    Smooth.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [85, 85, 0, 85, 0, 0, 0, 0]);
    Sharpen.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [85, 113, 0, 113, 0, 0, 0, 0]);
    Invert.apply(&mesh, &mut weights).unwrap();
    Invert.apply(&mesh, &mut weights).unwrap();
    assert_eq!(weights, [85, 113, 0, 113, 0, 0, 0, 0]);
    ContrastUp.apply(&mesh, &mut weights).unwrap();
    assert!(weights[0] < 85 && weights[1] < 113);
    ContrastDown.apply(&mesh, &mut weights).unwrap();
    assert!(weights[0].abs_diff(85) <= 1);
}

#[test]
fn mask_record_rejects_bad_version_data_or_topology_but_accepts_deformation() {
    let mut mesh = two_islands();
    let values = [0, 1, 127, 128, 254, 255, 0, 1];
    let mut e = encode(&mesh, &values).unwrap();
    mesh.vertices[1][0] += 0.1;
    assert_eq!(decode(&mesh, &e).unwrap(), values);
    mesh.faces[0].reverse();
    assert!(decode(&mesh, &e).is_err());
    mesh.faces[0].reverse();
    e.version = 2;
    assert!(decode(&mesh, &e).is_err());
    e.version = 1;
    e.payload = e.payload.replace("00017f80", "zz017f80");
    assert!(decode(&mesh, &e).is_err());
    assert!(encode(&mesh, &values[..4]).is_err());
}
#[test]
fn polygon_sets_reject_wrong_connectivity_and_ignore_open_edges() {
    use lamynus_core::sculpt_face_sets::{boundary_mask, decode, encode};
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2], vec![0, 2, 3], vec![4, 5, 6, 7]];
    let ids = [1, u32::MAX, 0];
    let mut ext = encode(&m, &ids).unwrap();
    assert!(encode(&m, &ids[..2]).is_err());
    m.vertices[0][2] += 0.4;
    assert_eq!(decode(&m, &ext).unwrap(), ids);
    assert_eq!(
        boundary_mask(&m, &ids).unwrap(),
        [255, 0, 255, 0, 0, 0, 0, 0]
    );
    assert_eq!(boundary_mask(&m, &[1, 1, 2]).unwrap(), [0; 8]);
    m.faces.swap(0, 1);
    assert!(decode(&m, &ext).is_err());
    m.faces.swap(0, 1);
    ext.payload = ext.payload.replace("ffffffff", "xxxxffff");
    assert!(decode(&m, &ext).is_err());
    ext.version = 2;
    assert!(decode(&m, &ext).is_err());
}
#[test]
fn visibility_round_trips_and_reads_legacy_face_sets() {
    use lamynus_core::sculpt_face_sets::{Visibility::*, decode_visibility, encode, encode_visibility};
    let mesh = two_islands();
    let ext = encode(&mesh, &[0, 7]).unwrap();
    assert!(!ext.payload.contains("hidden"));
    let mut state = decode_visibility(&mesh, &ext).unwrap();
    assert!(!state.change(ShowAll));
    assert!(state.change(Hide(7)));
    assert!(!state.change(Hide(7)));
    assert!(!state.change(Isolate(88)));
    assert_eq!(state.hidden_faces(), [false, true]);
    assert!(state.change(Isolate(7)));
    let mut ext = encode_visibility(&mesh, &state.ids, &state.hidden).unwrap();
    let mut loaded = decode_visibility(&mesh, &ext).unwrap();
    assert_eq!(loaded.hidden_faces(), [true, false]);
    assert!(loaded.change(Show(0)));
    assert!(loaded.hidden_faces().is_empty());
    assert!(loaded.change(Hide(0)));
    assert!(loaded.change(Hide(7)));
    assert_eq!(loaded.hidden_faces(), [true, true]);
    assert!(loaded.change(ShowAll));
    ext.payload = ext
        .payload
        .replace("\"hidden\":\"00000000\"", "\"hidden\":\"00000004\"");
    assert!(decode_visibility(&mesh, &ext).is_err());
}
#[test]
fn create_from_mask_uses_source_polygon_mean_and_ignores_hidden_sets() {
    use lamynus_core::sculpt_face_sets::{
        CreateFrom::{Mask, Visible},
        FaceSets,
    };
    let mut m = two_islands();
    m.faces = vec![vec![0, 1, 2, 3], vec![4, 5, 6], vec![4, 6, 7]];
    let mut sets = FaceSets {
        ids: vec![0, 3, 4],
        hidden: [4].into_iter().collect(),
    };
    let weights = [255, 255, 0, 0, 255, 0, 255, 255];
    let select = |pct| {
        Mask { cutoff: pct }
            .select(&m, &sets, Some(&weights))
            .unwrap()
    };
    assert_eq!(select(50), [0, 1]);
    assert_eq!(select(51), [1]);
    assert_eq!(select(66), [1]);
    assert!(select(67).is_empty());
    assert_eq!(Visible.select(&m, &sets, None).unwrap(), [0, 1]);
    assert_eq!(Visible.select(&m, &sets, Some(&[0; 8])).unwrap(), [0, 1]);
    assert!(
        Mask { cutoff: 50 }
            .select(&m, &sets, None)
            .unwrap()
            .is_empty()
    );
    assert!(
        Mask { cutoff: 0 }
            .select(&m, &sets, Some(&weights))
            .is_err()
    );
    assert!(
        Mask { cutoff: 101 }
            .select(&m, &sets, Some(&weights))
            .is_err()
    );
    assert!(
        Mask { cutoff: 50 }
            .select(&m, &sets, Some(&weights[..7]))
            .is_err()
    );
    sets.hidden.extend([0, 3]);
    assert!(Visible.select(&m, &sets, None).unwrap().is_empty());
    assert!(
        Mask { cutoff: 1 }
            .select(&m, &sets, Some(&weights))
            .unwrap()
            .is_empty()
    );
    sets.hidden.clear();
    assert_eq!(
        Mask { cutoff: 100 }
            .select(&m, &sets, Some(&weights))
            .unwrap(),
        [2]
    );
}
