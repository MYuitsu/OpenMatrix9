// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_core::budget::Limits;
use lamynus_exchange::{matrix_style::{MatrixStyle, StyleEntry}, lamynus_style::{convert_matrix_style, read_converted_style}};

#[test]
fn converted_style_preserves_bits_and_rejects_corruption() {
    let limits = Limits::default();
    let style = MatrixStyle { entries: vec![
        StyleEntry { name: "Count".into(), value_type: 2, value: 3_i32.to_le_bytes().to_vec() },
        StyleEntry { name: "Unset".into(), value_type: 3, value: f64::NAN.to_le_bytes().to_vec() },
    ] };
    let input = style.write(&limits).unwrap();
    let converted = convert_matrix_style(&input, &limits).unwrap();
    assert_eq!(read_converted_style(&converted, &limits).unwrap(), style);
    let mut damaged: serde_json::Value = serde_json::from_slice(&converted).unwrap();
    assert_eq!(damaged["metadata"]["payload"], "converted_matrix_mss");
    let metadata = damaged.as_object_mut().unwrap().remove("metadata").unwrap();
    assert_eq!(read_converted_style(&serde_json::to_vec(&damaged).unwrap(), &limits).unwrap(), style);
    damaged["metadata"] = serde_json::json!({"container":"Lamynus Style","payload":"gem_recipes"});
    assert!(read_converted_style(&serde_json::to_vec(&damaged).unwrap(), &limits).is_err());
    damaged["metadata"] = metadata;
    damaged["fields"]["entries"][0]["value"][0] = serde_json::json!(4);
    assert!(read_converted_style(&serde_json::to_vec(&damaged).unwrap(), &limits).is_err());
    assert!(read_converted_style(&converted[..converted.len()-1], &limits).is_err());
    let mut limited = limits; limited.max_bytes = 64;
    assert!(convert_matrix_style(&input, &limited).is_err());
}

#[test]
#[ignore = "requires the local Matrix 9 installation"]
fn installed_styles_convert_without_losing_entries() {
    fn visit(path: &std::path::Path, limits: &Limits, count: &mut usize) {
        for entry in std::fs::read_dir(path).unwrap() {
            let entry = entry.unwrap(); let kind = entry.file_type().unwrap();
            if kind.is_symlink() { continue; }
            if kind.is_dir() { visit(&entry.path(), limits, count); }
            else if entry.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("mss")) {
                let input = std::fs::read(entry.path()).unwrap();
                let output = convert_matrix_style(&input, limits).unwrap_or_else(|e| panic!("{}: {e:?}", entry.path().display()));
                assert_eq!(read_converted_style(&output, limits).unwrap().write(limits).unwrap(), input);
                *count += 1;
            }
        }
    }
    let mut count = 0;
    visit(std::path::Path::new(r"C:\Program Files (x86)\Matrix90\Defaults\Styles"), &Limits::default(), &mut count);
    assert!(count > 0);
    eprintln!("converted {count} installed styles in memory");
}
