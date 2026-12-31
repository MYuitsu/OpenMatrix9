// SPDX-License-Identifier: LGPL-2.1-or-later
//! Regression for retaining the topology of a generated faceted gemstone.
#![cfg(feature = "3dm-brep")]

#[test]
fn identical_gem_specs_regenerate_identical_native_sources() {
    use lamynus_core::{budget::Limits, gem::{GemSpec, build_mesh}};
    let limits = Limits::default();
    let spec = GemSpec::round(2., 1.24).unwrap();
    let first = lamynus_kernel::gem::gem_brep(&build_mesh(&spec).unwrap(), &limits).unwrap();
    let second = lamynus_kernel::gem::gem_brep(&build_mesh(&spec).unwrap(), &limits).unwrap();
    assert_eq!(first.source(), second.source());
}

#[test]
fn gem_source_hints_rebind_only_after_native_verification() {
    use lamynus_core::{budget::{Limits, Usage}, brep::topology_mapping::{decode_source_hint, encode_source_hint},
        gem::{GemCut, GemShape, GemSpec, build_mesh}};
    use lamynus_kernel::brep::capture_source_topology;
    let limits = Limits::default();
    for spec in [GemSpec::round(2., 1.24).unwrap(), GemSpec::oval(3., 2., 1.24).unwrap(),
        GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Simple, 2., 2., 1.24).unwrap(),
        GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Cabochon, 2., 2., 1.24).unwrap()] {
        let seed = lamynus_kernel::gem::gem_brep(&build_mesh(&spec).unwrap(), &limits).unwrap();
        let initial = capture_source_topology(seed.source(), 0.02, 0.3, &limits, |_, _| Ok(())).unwrap();
        let bytes = encode_source_hint(&initial.manifest(), &limits, |_, _| Ok(())).unwrap();
        let hint = decode_source_hint(&bytes, &limits, |_, _| Ok(())).unwrap();
        let available = limits.remaining_after(Usage { bytes: hint.storage_bytes().unwrap(), ..Usage::default() }).unwrap();
        let fresh = capture_source_topology(seed.source(), 0.02, 0.3, &available, |_, _| Ok(())).unwrap();
        let rebound = fresh.into_rebound_for_source_hint(&hint, initial.brep().topology(), &available, |_, _| Ok(())).unwrap();
        assert_eq!(rebound.brep().topology(), initial.brep().topology());
        assert_eq!(rebound.brep().source(), seed.source());
        let mut corrupt = bytes.clone(); corrupt[60] ^= 1;
        let hint = decode_source_hint(&corrupt, &limits, |_, _| Ok(())).unwrap();
        let fresh = capture_source_topology(seed.source(), 0.02, 0.3, &limits, |_, _| Ok(())).unwrap();
        assert!(fresh.into_rebound_for_source_hint(&hint, initial.brep().topology(), &limits, |_, _| Ok(())).is_err());
    }
}

#[test]
#[ignore = "generated gem shape-set restore reports a topology descriptor mismatch"]
fn generated_gem_shape_set_restores_attested_topology() {
    use lamynus_core::{budget::Limits, gem::{GemSpec, build_mesh}};
    use lamynus_kernel::brep::{capture_source_topology, capture_source_with_shape_set};
    let limits = Limits::default();
    let mesh = build_mesh(&GemSpec::round(2., 1.24).unwrap()).unwrap();
    let seed = lamynus_kernel::gem::gem_brep(&mesh, &limits).unwrap();
    let captured = capture_source_topology(seed.source(), 0.02, 0.3, &limits, |_, _| Ok(())).unwrap();
    let (original, proof) = captured.into_parts();
    let named = capture_source_with_shape_set(original.source(), 0.02, 0.3, &limits, |_, _| Ok(())).unwrap()
        .into_rebound_for_brep(&original, &proof, &limits, |_, _| Ok(())).unwrap();
    let restored = named.restore(0.02, 0.3, &limits, |_, _| Ok(())).unwrap();
    assert_eq!(restored.topology(), original.topology());
}

#[test]
#[ignore = "generated gem shape-set restore reports a topology descriptor mismatch"]
fn generated_gem_cuts_restore_attested_topology() {
    use lamynus_core::{budget::Limits, gem::{GemCut, GemShape, GemSpec, build_mesh}};
    use lamynus_kernel::brep::{capture_source_topology, capture_source_with_shape_set};
    let cases = [
        ("oval diamond", GemSpec::oval(3., 2., 1.24).unwrap()),
        ("round simple", GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Simple, 2., 2., 1.24).unwrap()),
        ("round cabochon", GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Cabochon, 2., 2., 1.24).unwrap()),
    ];
    let limits = Limits::default();
    let mut failures = Vec::new();
    for (name, spec) in cases {
        let result = (|| -> Result<(), String> {
            let mesh = build_mesh(&spec).map_err(|error| format!("mesh: {error:?}"))?;
            let seed = lamynus_kernel::gem::gem_brep(&mesh, &limits).map_err(|error| format!("B-rep: {error:?}"))?;
            let captured = capture_source_topology(seed.source(), 0.02, 0.3, &limits, |_, _| Ok(()))
                .map_err(|error| format!("capture: {error:?}"))?;
            let (original, proof) = captured.into_parts();
            let named = capture_source_with_shape_set(original.source(), 0.02, 0.3, &limits, |_, _| Ok(()))
                .map_err(|error| format!("packet: {error:?}"))?
                .into_rebound_for_brep(&original, &proof, &limits, |_, _| Ok(()))
                .map_err(|error| format!("proof: {error:?}"))?;
            let restored = named.restore(0.02, 0.3, &limits, |_, _| Ok(()))
                .map_err(|error| format!("restore: {error:?}"))?;
            if restored.topology() != original.topology() { return Err("topology changed".to_owned()); }
            if restored.source() != original.source() { return Err("canonical source changed".to_owned()); }
            Ok(())
        })();
        match result { Ok(()) => eprintln!("{name}: ok"), Err(error) => failures.push(format!("{name}: {error}")) }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "cross-process native descriptor diagnostic; not a persistent attestation"]
fn generated_gem_source_descriptors_match_across_processes() {
    use lamynus_core::{budget::Limits, gem::{GemCut, GemShape, GemSpec, build_mesh}};
    use lamynus_kernel::brep::capture_source_topology;
    use sha2::{Digest, Sha256};
    fn signature(source: &str) -> [u8; 32] {
        let snapshot = capture_source_topology(source, 0.02, 0.3, &Limits::default(), |_, _| Ok(())).unwrap();
        let manifest = snapshot.manifest();
        let mut hash = Sha256::new();
        for group in [manifest.faces, manifest.edges, manifest.vertices] {
            hash.update((group.len() as u64).to_le_bytes());
            for item in group { hash.update(item); }
            assert_eq!(group.iter().collect::<std::collections::BTreeSet<_>>().len(), group.len(), "ambiguous source descriptors");
        }
        for group in [manifest.face_edges, manifest.edge_vertices] {
            hash.update((group.len() as u64).to_le_bytes());
            for item in group { hash.update(item.parent.to_le_bytes()); hash.update(item.child.to_le_bytes()); hash.update([item.orientation]); }
        }
        hash.finalize().into()
    }
    if let Some(source) = std::env::var_os("LAMYNUS_GEM_TOPOLOGY_PROBE_SOURCE") {
        let result = std::env::var_os("LAMYNUS_GEM_TOPOLOGY_PROBE_RESULT").unwrap();
        std::fs::write(result, signature(&std::fs::read_to_string(source).unwrap())).unwrap();
        return;
    }
    struct Cleanup(Vec<std::path::PathBuf>);
    impl Drop for Cleanup { fn drop(&mut self) { for path in &self.0 { let _ = std::fs::remove_file(path); } } }
    let nonce = uuid::Uuid::new_v4();
    let paths = Cleanup(vec![std::env::temp_dir().join(format!("lamynus-gem-probe-{nonce}.brep")),
        std::env::temp_dir().join(format!("lamynus-gem-probe-{nonce}.sha"))]);
    for (name, spec) in [
        ("round diamond", GemSpec::round(2., 1.24).unwrap()),
        ("oval diamond", GemSpec::oval(3., 2., 1.24).unwrap()),
        ("round simple", GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Simple, 2., 2., 1.24).unwrap()),
        ("round cabochon", GemSpec::from_outer_dimensions(GemShape::Round, GemCut::Cabochon, 2., 2., 1.24).unwrap()),
    ] {
        let mesh = build_mesh(&spec).unwrap();
        let seed = lamynus_kernel::gem::gem_brep(&mesh, &Limits::default()).unwrap();
        std::fs::write(&paths.0[0], seed.source()).unwrap();
        let expected = signature(seed.source());
        for run in 0..3 {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "generated_gem_source_descriptors_match_across_processes"])
                .env("LAMYNUS_GEM_TOPOLOGY_PROBE_SOURCE", &paths.0[0]).env("LAMYNUS_GEM_TOPOLOGY_PROBE_RESULT", &paths.0[1])
                .output().unwrap();
            assert!(output.status.success(), "{name}/{run}: {}", String::from_utf8_lossy(&output.stderr));
            assert_eq!(std::fs::read(&paths.0[1]).unwrap(), expected, "{name}/{run}");
        }
    }
}

#[test]
#[ignore = "cross-process mapping-hint experiment; not an archive implementation"]
fn source_hints_are_rechecked_against_a_fresh_native_read() {
    use lamynus_core::{budget::Limits, brep::{BrepTopology, topology_mapping::{Descriptor, Incidence, Manifest, match_manifests}},
        gem::{GemSpec, build_mesh}};
    use lamynus_kernel::brep::capture_source_topology;
    use serde_json::{Value, json};

    fn verify(source: &str, wire: &Value) -> Result<BrepTopology, lamynus_core::Error> {
        let limits = Limits::default();
        let captured = capture_source_topology(source, 0.02, 0.3, &limits, |_, _| Ok(()))
            .map_err(|_| lamynus_core::Error::Invalid("native capture"))?;
        let native = captured.manifest();
        let decode = |field: &str| serde_json::from_value::<Vec<Descriptor>>(wire[field].clone())
            .map_err(|_| lamynus_core::Error::Invalid("hint descriptors"));
        let incidence = |field: &str| -> Result<Vec<Incidence>, lamynus_core::Error> {
            let values: Vec<(u32, u32, u8)> = serde_json::from_value(wire[field].clone())
                .map_err(|_| lamynus_core::Error::Invalid("hint incidence"))?;
            Ok(values.into_iter().map(|(parent, child, orientation)| Incidence { parent, child, orientation }).collect())
        };
        let hash: [u8; 32] = serde_json::from_value(wire["source"].clone()).map_err(|_| lamynus_core::Error::Invalid("hint source"))?;
        let topology: BrepTopology = serde_json::from_value(wire["topology"].clone()).map_err(|_| lamynus_core::Error::Invalid("hint topology"))?;
        let faces = decode("faces")?; let edges = decode("edges")?; let vertices = decode("vertices")?;
        let face_edges = incidence("face_edges")?; let edge_vertices = incidence("edge_vertices")?;
        // The kernel identity comes from the fresh capture, never from this wire data.
        let hints = Manifest { source_sha256: hash, kernel: native.kernel, faces: &faces, edges: &edges,
            vertices: &vertices, face_edges: &face_edges, edge_vertices: &edge_vertices };
        let mapping = match_manifests(&hints, &native, &limits)?;
        mapping.reorder_topology(&topology, &captured.brep().topology().face_edges, &limits)
    }
    if let Some(path) = std::env::var_os("LAMYNUS_GEM_HINT_PROBE") {
        let data: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let source = data["brep"].as_str().unwrap();
        let expected: BrepTopology = serde_json::from_value(data["hint"]["topology"].clone()).unwrap();
        assert_eq!(verify(source, &data["hint"]).unwrap(), expected);
        let mut bad = data["hint"].clone();
        bad["faces"][0][0] = json!((bad["faces"][0][0].as_u64().unwrap() ^ 1) as u8);
        assert!(verify(source, &bad).is_err());
        let mut bad = data["hint"].clone();
        bad["source"][0] = json!((bad["source"][0].as_u64().unwrap() ^ 1) as u8);
        assert!(verify(source, &bad).is_err());
        let mut bad = data["hint"].clone();
        bad["face_edges"][0][2] = json!(4);
        assert!(verify(source, &bad).is_err());
        let mut bad = data["hint"].clone();
        bad["faces"][0] = bad["faces"][1].clone();
        assert!(verify(source, &bad).is_err());
        let mut bad = data["hint"].clone();
        bad["face_edges"][0][2] = json!((bad["face_edges"][0][2].as_u64().unwrap() + 1) % 4);
        assert!(verify(source, &bad).is_err());
        return;
    }
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let path = Cleanup(std::env::temp_dir().join(format!("lamynus-gem-hints-{}.json", uuid::Uuid::new_v4())));
    for spec in [GemSpec::round(2., 1.24).unwrap(), GemSpec::oval(3., 2., 1.24).unwrap()] {
        let seed = lamynus_kernel::gem::gem_brep(&build_mesh(&spec).unwrap(), &Limits::default()).unwrap();
        let capture = capture_source_topology(seed.source(), 0.02, 0.3, &Limits::default(), |_, _| Ok(())).unwrap();
        let m = capture.manifest();
        let incidences = |group: &[Incidence]| group.iter().map(|x| (x.parent, x.child, x.orientation)).collect::<Vec<_>>();
        let hint = json!({"source": m.source_sha256, "topology": capture.brep().topology(), "faces": m.faces,
            "edges": m.edges, "vertices": m.vertices, "face_edges": incidences(m.face_edges), "edge_vertices": incidences(m.edge_vertices)});
        std::fs::write(&path.0, serde_json::to_vec(&json!({"brep": seed.source(), "hint": hint})).unwrap()).unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "source_hints_are_rechecked_against_a_fresh_native_read"])
            .env("LAMYNUS_GEM_HINT_PROBE", &path.0).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}

