// SPDX-License-Identifier: LGPL-2.1-or-later
use std::collections::BTreeMap;
use lamynus_core::budget::Limits;
use lamynus_exchange::matrix_gem_metadata::MatrixGemGuides;

fn quarter_circle() -> BTreeMap<String, String> {
    [
        ("CPT0", "[2];1,0,0;1,1,0;0,1,0"),
        ("CPT1", "[3];0;0;1;1"),
        ("CPT2", "[2];1;0.7071067811865476;1"),
        ("CPT3", "2"), ("CPT4", "[1];0;1"),
        ("ProngPointCount", "1"), ("ProngPoint0", "0.5"), ("ProngPointLayer0", "3"),
    ].into_iter().map(|(key, value)| (key.into(), value.into())).collect()
}

fn payload(fields: &BTreeMap<String, String>) -> Vec<u8> {
    fn string(out: &mut Vec<u8>, value: &str) {
        let utf16: Vec<_> = value.encode_utf16().chain(std::iter::once(0)).collect();
        out.extend((utf16.len() as u32).to_le_bytes());
        for c in utf16 { out.extend(c.to_le_bytes()); }
    }
    let mut bytes = vec![0x40];
    bytes.extend(((fields.len() + 1) as u32).to_le_bytes());
    for (key, value) in fields.iter().map(|(k,v)| (k.as_str(),v.as_str())).chain(std::iter::once(("ID", "Gem"))) {
        bytes.extend(3u32.to_le_bytes());
        for text in ["MatrixICGem", key, value] { string(&mut bytes, text); }
    }
    bytes.extend(crc32fast::hash(&bytes).to_le_bytes());
    bytes
}

#[test]
fn payload_checks_crc_identity_truncation_and_duplicates() {
    let limits = Limits::default();
    let valid = payload(&quarter_circle());
    let guides = MatrixGemGuides::from_rhinoscript_payload(&valid, &limits).unwrap();
    assert!((guides.prong_point(0, &limits).unwrap()[0] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);
    let mut corrupt = valid.clone();
    corrupt[6] ^= 1;
    assert!(MatrixGemGuides::from_rhinoscript_payload(&corrupt, &limits).is_err());
    assert!(MatrixGemGuides::from_rhinoscript_payload(&valid[..valid.len()-1], &limits).is_err());
    let mut duplicate = quarter_circle();
    duplicate.insert("ID".into(), "Gem".into());
    assert!(MatrixGemGuides::from_rhinoscript_payload(&payload(&duplicate), &limits).is_err());
}

#[test]
fn rational_prong_parameter_is_evaluated_in_original_domain() {
    let limits = Limits::default();
    let guides = MatrixGemGuides::from_fields(&quarter_circle(), &limits).unwrap();
    assert_eq!(guides.prongs[0].group, 3);
    let point = guides.prong_point(0, &limits).unwrap();
    let expected = std::f64::consts::FRAC_1_SQRT_2;
    assert!((point[0] - expected).abs() < 1e-12);
    assert!((point[1] - expected).abs() < 1e-12);
    assert!(point[2].abs() < 1e-12);
}

#[test]
fn rejects_invalid_fields_before_any_curve_is_used() {
    let limits = Limits::default();
    for (key, value) in [("CPT1", "[3];0;1;0;1"), ("CPT2", "[2];1;0;1"),
        ("ProngPoint0", "nan"), ("ProngPoint0", "1.1"), ("CPT0", "[2];1,0,0")]
    {
        let mut fields = quarter_circle();
        fields.insert(key.into(), value.into());
        assert!(MatrixGemGuides::from_fields(&fields, &limits).is_err(), "{key}={value}");
    }
}

// Diagnostic only: candidate byte strings are not proof of 3DM object ownership.
#[test]
#[ignore = "requires a locally installed Matrix9 gemstone library"]
fn installed_candidate_fields_decode_and_evaluate() {
    fn read_string(bytes: &[u8], pos: &mut usize) -> Option<String> {
        let length = u32::from_le_bytes(bytes.get(*pos..*pos + 4)?.try_into().ok()?) as usize;
        *pos += 4;
        if length == 0 || length > 100_000 { return None; }
        let raw = bytes.get(*pos..pos.checked_add(length.checked_mul(2)?)?)?;
        *pos += length * 2;
        let words: Vec<_> = raw.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        if words.last() != Some(&0) || words[..words.len()-1].contains(&0) { return None; }
        String::from_utf16(&words[..words.len()-1]).ok()
    }
    fn walk(path: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() { walk(&path, files); }
            else if path.extension().is_some_and(|s| s.eq_ignore_ascii_case("3dm")) { files.push(path); }
        }
    }
    let root = std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\ICGems");
    let mut files = Vec::new();
    walk(root, &mut files);
    let mut marker = vec![3,0,0,0,12,0,0,0];
    marker.extend("MatrixICGem\0".encode_utf16().flat_map(u16::to_le_bytes));
    let limits = Limits::default();
    let mut total_prongs = 0;
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let mut fields = BTreeMap::new();
        for (index, _) in bytes.windows(marker.len()).enumerate().filter(|(_, w)| *w == marker) {
            let mut pos = index + marker.len();
            if let (Some(key), Some(value)) = (read_string(&bytes, &mut pos), read_string(&bytes, &mut pos)) {
                if let Some(old) = fields.insert(key, value.clone()) { assert_eq!(old, value); }
            }
        }
        let guides = MatrixGemGuides::from_fields(&fields, &limits)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for i in 0..guides.prongs.len() {
            let p = guides.prong_point(i, &limits).unwrap();
            assert!(p.iter().all(|v| v.is_finite()));
        }
        total_prongs += guides.prongs.len();
    }
    assert_eq!(files.len(), 57);
    println!("decoded {} candidate gems and evaluated {total_prongs} prong points", files.len());
}

#[test]
#[ignore = "requires the locally built native owner and Matrix9 library"]
fn installed_payloads_are_read_from_the_owning_3dm_object() {
    fn walk(path: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() { walk(&path, files); }
            else if path.extension().is_some_and(|s| s.eq_ignore_ascii_case("3dm")) { files.push(path); }
        }
    }
    let native = std::env::var_os("LAMYNUS_MATRIX_GEM_INSPECTOR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| r"L:\lamynus-target\native-gem-inspection\Release\lamynus-exchange-native.exe".into());
    let mut files = Vec::new();
    walk(std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Library\ICGems"), &mut files);
    assert_eq!(files.len(), 57);
    let limits = Limits::default();
    let mut point_count = 0;
    for path in files {
        let output = std::process::Command::new(&native).arg("--inventory-matrix-gem").arg(&path).output().unwrap();
        assert!(output.status.success(), "{}: {}", path.display(), String::from_utf8_lossy(&output.stderr));
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let records: Vec<_> = value["objects"].as_array().unwrap().iter()
            .flat_map(|object| object["userdata"].as_array().unwrap().iter())
            .filter(|record| record.get("payload_hex").is_some()).collect();
        assert_eq!(records.len(), 1, "{}", path.display());
        let hex = records[0]["payload_hex"].as_str().unwrap().as_bytes();
        assert_eq!(hex.len() % 2, 0);
        let bytes: Vec<_> = hex.chunks_exact(2).map(|part| {
            u8::from_str_radix(std::str::from_utf8(part).unwrap(), 16).unwrap()
        }).collect();
        let guides = MatrixGemGuides::from_rhinoscript_payload(&bytes, &limits)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for i in 0..guides.prongs.len() {
            assert!(guides.prong_point(i, &limits).unwrap().iter().all(|v| v.is_finite()));
        }
        point_count += guides.prongs.len();
    }
    assert_eq!(point_count, 766);
}
