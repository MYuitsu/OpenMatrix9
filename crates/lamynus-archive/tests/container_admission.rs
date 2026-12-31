// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_archive::Archive;
use lamynus_core::{
    Error,
    budget::Limits,
    geometry::{Cloud, Curve, Geometry, Mesh, NurbsCurve},
    model::{Document, Entity},
};
use sha2::{Digest, Sha256};

#[test]
fn sparse_sculpt_edge_channels_roundtrip_above_text_limits() {
    use lamynus_core::sculpt_face_sets::edges::{self, Kind, Marks};
    let mut marks = Marks::default();
    let mut mesh = Mesh {
        vertices: vec![],
        faces: vec![],
        normals: vec![],
        colors: vec![],
        corner_uvs: vec![],
    };
    for i in 0..800 {
        let x = i as f64 * 2.;
        mesh.vertices.extend([[x, 0., 0.], [x + 1., 0., 0.], [x, 1., 0.]]);
        mesh.faces.push(vec![3 * i, 3 * i + 1, 3 * i + 2]);
        marks.set([3 * i, 3 * i + 1], Kind::Sharp, 100).unwrap();
        marks.set([3 * i + 1, 3 * i], Kind::Crease, 50).unwrap();
        marks.set([3 * i, 3 * i + 1], Kind::Bevel, 75).unwrap();
    }
    let limits = Limits::default();
    let ext = marks.encode(&mesh).unwrap();
    assert!(ext.payload.len() > limits.max_name_bytes);
    let mut e = Entity::new("Marked mesh", Geometry::Mesh(mesh.clone()), None);
    let id = e.id;
    e.extensions.insert(edges::SLOT.into(), ext);
    let mut doc = Document::new("Edge channels");
    doc.entities.insert(id, e);
    let bytes = Archive::encode(&doc, &limits).unwrap();
    let saved = Archive::decode(&bytes, &limits).unwrap();
    assert_eq!(Marks::decode(&mesh, saved.entities[&id].extension(edges::SLOT).unwrap()).unwrap(), marks);
    doc.entities.get_mut(&id).unwrap().geometry = Geometry::Point([0.; 3]);
    assert!(Archive::encode(&doc, &limits).is_err());
}

#[test]
fn face_material_channel_is_budgeted_as_mesh_data_and_checks_references() {
    use lamynus_core::{
        exchange::RenderMaterial,
        geometry::{Geometry, Mesh},
        identity::MaterialId,
        model::Entity,
        sculpt_face_sets::materials,
    };
    let limits = lamynus_core::budget::Limits::default();
    let mut doc = Document::new("Face material admission");
    let id = MaterialId::new();
    let mut mesh = Mesh {
        vertices: Vec::new(),
        faces: Vec::new(),
        colors: Vec::new(),
        normals: Vec::new(),
        corner_uvs: Vec::new(),
    };
    for i in 0..2200 {
        let x = i as f64 * 2.;
        mesh.vertices.extend([[x, 0., 0.], [x + 1., 0., 0.], [x, 1., 0.]]);
        mesh.faces.push(vec![3 * i, 3 * i + 1, 3 * i + 2]);
    }
    let ext = materials::encode(&mesh, &vec![Some(id); mesh.faces.len()]).unwrap();
    assert!(ext.payload.len() > limits.max_name_bytes);
    let mut entity = Entity::new("Panels", Geometry::Mesh(mesh), None);
    let key = entity.id;
    entity.extensions.insert(materials::SLOT.into(), ext.clone());
    doc.entities.insert(key, entity);
    assert!(lamynus_archive::Archive::encode(&doc, &limits).is_err());
    doc.exchange.materials.insert(id, RenderMaterial {
        id, name: "Panel".into(), diffuse: [160, 160, 160, 255],
    });
    let bytes = lamynus_archive::Archive::encode(&doc, &limits).unwrap();
    let saved = lamynus_archive::Archive::decode(&bytes, &limits).unwrap();
    assert_eq!(saved.entities[&key].extension(materials::SLOT), Some(&ext));
}


fn fixture() -> Document {
    let mut d = Document::new("mixed document");
    for (label, g) in [
        ("point", Geometry::Point([1., 2., 3.])),
        (
            "rational",
            Geometry::Curve(Curve::Nurbs(NurbsCurve {
                degree: 2,
                poles: vec![[10., 0., 0.], [10., 10., 0.], [0., 10., 0.]],
                weights: vec![1., std::f64::consts::FRAC_1_SQRT_2, 1.],
                knots: vec![0., 0., 0., 1., 1., 1.],
                domain: [0., 1.],
                periodic: false,
                reversed: false,
                seam: None,
            })),
        ),
        (
            "mesh",
            Geometry::Mesh(Mesh {
                vertices: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
                faces: vec![vec![0, 1, 2]],
                normals: vec![],
                colors: vec![],

                corner_uvs: Vec::new(),
            }),
        ),
        (
            "cloud",
            Geometry::Cloud(Cloud {
                points: vec![[3., 4., 5.], [6., 7., 8.]],
                normals: vec![],
                colors: vec![[255, 0, 0, 255], [0, 255, 0, 255]],
                hidden: vec![false, true],
            }),
        ),
    ] {
        let e = Entity::new(label, g, d.current_layer);
        d.entities.insert(e.id, e);
    }
    d
}
fn pack_json(json: &[u8]) -> Vec<u8> {
    // Schema 4: 16-byte header, one 72-byte metadata entry, then payload.
    let mut out = vec![0u8; 88];
    out[..8].copy_from_slice(b"LAMX\r\n\x1a\n");
    out[8..12].copy_from_slice(&4u32.to_le_bytes());
    out[12..16].copy_from_slice(&1u32.to_le_bytes());
    out[16..20].copy_from_slice(&1u32.to_le_bytes());
    out[40..48].copy_from_slice(&88u64.to_le_bytes());
    out[48..56].copy_from_slice(&(json.len() as u64).to_le_bytes());
    out[56..88].copy_from_slice(&Sha256::digest(json));
    out.extend_from_slice(json);
    out
}
#[test]
fn typed_document_roundtrip_preserves_master_identity_basis_attributes_and_channels() {
    let d = fixture();
    let bytes = Archive::encode(&d, &Limits::default()).unwrap();
    let decoded = Archive::decode(&bytes, &Limits::default()).unwrap();
    assert_eq!(decoded, d);
    assert_eq!(decoded.entities.len(), 4);
}

#[test]
fn encode_admission_refuses_during_serialization_without_returning_partial_archive() {
    let document = fixture();
    let limits = Limits::default();
    let mut calls = 0;
    let error = Archive::encode_with_admission(&document, &limits, |_, pending| {
        calls += 1;
        if calls > 2 && pending > 0 { Err(Error::Canceled) } else { Ok(()) }
    }).unwrap_err();
    assert_eq!(error, Error::Canceled);
    assert!(calls > 2);
    assert!(matches!(Archive::encode_with_admission(&document, &limits, |live, pending| {
        if live + pending > 128 { Err(Error::Budget("fixture archive")) } else { Ok(()) }
    }), Err(Error::Budget("fixture archive"))));
    let encoded = Archive::encode_with_admission(&document, &limits, |_, _| Ok(())).unwrap();
    assert_eq!(Archive::decode(&encoded, &limits).unwrap(), document);
}

#[test]
fn encode_checks_cancellation_while_copying_a_large_resource() {
    use lamynus_core::resource::{Resource, ResourceKind};
    let limits = Limits::default();
    let mut document = fixture();
    let data = vec![0x5a; 4 * 1024 * 1024];
    let resource = Resource::from_bytes("large", ResourceKind::OpaqueBinary, &data, &limits).unwrap();
    document.resources.insert(resource.id, resource);
    let mut checkpoints = 0;
    let result = Archive::encode_with_admission(&document, &limits, |live, pending| {
        if live >= data.len() as u64 && pending == 0 {
            checkpoints += 1;
            if checkpoints == 5 { return Err(Error::Canceled); }
        }
        Ok(())
    });
    assert_eq!(result, Err(Error::Canceled));
    assert_eq!(checkpoints, 5);
    let encoded = Archive::encode_with_admission(&document, &limits, |_, _| Ok(())).unwrap();
    assert_eq!(Archive::decode(&encoded, &limits).unwrap(), document);
}
#[test]
fn document_nodes_are_not_json_scalar_token_count() {
    let mut document = Document::new("parser structural units");
    let mesh = Mesh {
        vertices: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        faces: (0..100).map(|_| vec![0, 1, 2]).collect(),
        normals: vec![], colors: vec![], corner_uvs: vec![],
    };
    let entity = Entity::new("mesh", Geometry::Mesh(mesh), document.current_layer);
    document.entities.insert(entity.id, entity);
    let used = document.validate(&Limits::default()).unwrap();
    let limits = Limits { max_nodes: used.nodes + 8, ..Limits::default() };
    let bytes = Archive::encode(&document, &limits).unwrap();
    assert_eq!(Archive::decode(&bytes, &limits).unwrap(), document);
    let mut oversized = document.clone();
    let Geometry::Mesh(mesh) = &mut oversized.entities.values_mut().next().unwrap().geometry else { panic!("expected mesh") };
    mesh.faces.extend((0..16).map(|_| vec![0, 1, 2]));
    let oversized_bytes = Archive::encode(&oversized, &Limits::default()).unwrap();
    assert!(matches!(Archive::decode(&oversized_bytes, &limits), Err(Error::Budget("nodes"))),
        "the typed document must still respect its structural node limit");
    let tight_bytes = Limits { max_bytes: bytes.len() as u64 + 64, ..limits };
    assert!(Archive::decode(&bytes, &tight_bytes).is_err(), "JSON preflight remains byte-bounded");
    assert!(lamynus_archive::admit_json(br#"{"a":[1,2,3]}"#, &Limits { max_nodes: 3, ..Limits::default() }).is_err(),
        "generic untrusted JSON must retain its explicit token limit");
}

#[test]
fn checksum_truncation_version_and_trailing_payload_corruption_reject() {
    let bytes = Archive::encode(&fixture(), &Limits::default()).unwrap();
    let mut corrupt = bytes.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    assert!(Archive::decode(&corrupt, &Limits::default()).is_err());
    assert!(Archive::decode(&bytes[..bytes.len() - 1], &Limits::default()).is_err());
    let mut version = bytes.clone();
    version[8..12].copy_from_slice(&99u32.to_le_bytes());
    assert!(matches!(
        Archive::decode(&version, &Limits::default()),
        Err(Error::Unsupported(_))
    ));
    let mut trailing = bytes;
    trailing.push(0);
    assert!(Archive::decode(&trailing, &Limits::default()).is_err());
}
#[test]
fn offset_and_length_overflow_are_rejected_before_payload_allocation() {
    let bytes = Archive::encode(&fixture(), &Limits::default()).unwrap();
    for (offset, length) in [(u64::MAX, 1), (88, u64::MAX), (16, 1)] {
        let mut bad = bytes.clone();
        bad[40..48].copy_from_slice(&offset.to_le_bytes());
        bad[48..56].copy_from_slice(&length.to_le_bytes());
        assert!(Archive::decode(&bad, &Limits::default()).is_err());
    }
    let mut count = bytes;
    count[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Archive::decode(&count, &Limits::default()).is_err());
}
#[test]
fn overlapping_chunks_are_rejected_even_with_valid_payload_checksums() {
    let json = serde_json::to_vec(&fixture()).unwrap();
    let mut out = vec![0u8; 160];
    out[..8].copy_from_slice(b"LAMX\r\n\x1a\n");
    out[8..12].copy_from_slice(&4u32.to_le_bytes());
    out[12..16].copy_from_slice(&2u32.to_le_bytes());
    for start in [16, 88] {
        out[start..start + 4].copy_from_slice(&1u32.to_le_bytes());
        out[start + 24..start + 32].copy_from_slice(&160u64.to_le_bytes());
        out[start + 32..start + 40].copy_from_slice(&(json.len() as u64).to_le_bytes());
        out[start + 40..start + 72].copy_from_slice(&Sha256::digest(&json));
    }
    out[96] = 1;
    out.extend_from_slice(&json);
    assert_eq!(
        Archive::decode(&out, &Limits::default()),
        Err(Error::Invalid("chunk overlap"))
    );
}
#[test]
fn duplicate_json_identity_is_rejected_without_silent_last_record_wins() {
    let d = fixture();
    let (id, e) = d.entities.iter().next().unwrap();
    let mut value = serde_json::to_value(&d).unwrap();
    value["entities"] = serde_json::json!({});
    let text = serde_json::to_string(&value).unwrap();
    let entity = serde_json::to_string(e).unwrap();
    let duplicate = format!("\"entities\":{{\"{id}\":{entity},\"{id}\":{entity}}}");
    let text = text.replace("\"entities\":{}", &duplicate);
    assert_eq!(
        Archive::decode(&pack_json(text.as_bytes()), &Limits::default()),
        Err(Error::Invalid("duplicate JSON key"))
    );
}

#[test]
fn uuid_spelling_aliases_cannot_overwrite_a_different_master_during_typed_decode() {
    let mut d = Document::new("UUID aliases");
    let mut entity = Entity::new("first", Geometry::Point([1., 2., 3.]), None);
    entity.id = lamynus_core::identity::ObjectId(
        uuid::Uuid::parse_str("10000000-0000-4000-8000-abcdef123456").unwrap(),
    );
    d.entities.insert(entity.id, entity.clone());
    let mut value = serde_json::to_value(d).unwrap();
    value["entities"] = serde_json::json!({});
    let text = serde_json::to_string(&value).unwrap();
    let first = serde_json::to_string(&entity).unwrap();
    entity.geometry = Geometry::Point([9., 8., 7.]);
    let second = serde_json::to_string(&entity).unwrap();
    for alias in [
        entity.id.to_string().to_uppercase(),
        entity.id.0.simple().to_string(),
        format!("{{{}}}", entity.id),
    ] {
        let map = format!(
            "\"entities\":{{\"{}\":{first},\"{alias}\":{second}}}",
            entity.id
        );
        let input = text.replace("\"entities\":{}", &map);
        assert_eq!(
            Archive::decode(&pack_json(input.as_bytes()), &Limits::default()),
            Err(Error::Invalid("noncanonical UUID map key"))
        );
    }
}
#[test]
fn unknown_fields_and_missing_required_metadata_do_not_migrate_implicitly() {
    let mut value = serde_json::to_value(fixture()).unwrap();
    value["unknown_field"] = serde_json::json!(true);
    assert!(
        Archive::decode(
            &pack_json(&serde_json::to_vec(&value).unwrap()),
            &Limits::default()
        )
        .is_err()
    );
    value.as_object_mut().unwrap().remove("unknown_field");
    value.as_object_mut().unwrap().remove("page_unit");
    assert!(
        Archive::decode(
            &pack_json(&serde_json::to_vec(&value).unwrap()),
            &Limits::default()
        )
        .is_err()
    );
}
#[test]
fn generic_json_nodes_and_archive_bytes_are_preflighted_before_typed_decode() {
    let bytes = Archive::encode(&fixture(), &Limits::default()).unwrap();
    let limits = Limits {
        max_nodes: 3,
        ..Limits::default()
    };
    assert!(matches!(
        lamynus_archive::admit_json(&serde_json::to_vec(&fixture()).unwrap(), &limits),
        Err(Error::Budget(_))
    ));
    let byte_limits = Limits { max_bytes: bytes.len() as u64, ..Limits::default() };
    assert!(matches!(Archive::decode(&bytes, &byte_limits), Err(Error::Budget(_))));
    let deep = "[".repeat(40) + &"]".repeat(40);
    assert!(matches!(
        Archive::decode(&pack_json(deep.as_bytes()), &Limits::default()),
        Err(Error::Budget(_))
    ));
}
