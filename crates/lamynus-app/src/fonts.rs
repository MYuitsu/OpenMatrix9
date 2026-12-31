// SPDX-License-Identifier: LGPL-2.1-or-later
//! The font families installed on this computer, for the builders' Font lists (Matrix 9:
//! "the drop-down menu displays all fonts installed on your system"). The fonts are read on
//! a background thread the first time a list is asked for; until then the list is empty and
//! the panel shows the add-on's own short list.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(w) = std::env::var("WINDIR") {
        dirs.push(PathBuf::from(w).join("Fonts"));
    }
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(l).join("Microsoft").join("Windows").join("Fonts"));
    }
    for d in ["/usr/share/fonts", "/usr/local/share/fonts", "/Library/Fonts", "/System/Library/Fonts"] {
        dirs.push(PathBuf::from(d));
    }
    if let Ok(h) = std::env::var("HOME") {
        dirs.push(PathBuf::from(h).join(".fonts"));
    }
    dirs
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth > 0 {
                walk(&p, depth - 1, out);
            }
        } else if p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
        {
            out.push(p);
        }
    }
}

/// The family names in one font file (a collection holds several).
fn families_in(path: &Path, out: &mut Vec<String>) {
    let Ok(data) = std::fs::read(path) else { return };
    let n = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
    for index in 0..n {
        let Ok(face) = ttf_parser::Face::parse(&data, index) else { continue };
        let name = |id: u16| {
            face.names().into_iter().filter(|n| n.name_id == id && n.is_unicode()).find_map(|n| n.to_string())
        };
        if let Some(f) = name(ttf_parser::name_id::TYPOGRAPHIC_FAMILY).or_else(|| name(ttf_parser::name_id::FAMILY)) {
            out.push(f);
        }
    }
}

/// Every installed font family, sorted, without repeats; empty while still being read.
pub fn installed_families() -> &'static [String] {
    static FAMILIES: OnceLock<Vec<String>> = OnceLock::new();
    static STARTED: std::sync::Once = std::sync::Once::new();
    if let Some(f) = FAMILIES.get() {
        return f;
    }
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("lamynus-fonts".into()).spawn(|| {
            let _ = FAMILIES.set(read_families());
        });
    });
    FAMILIES.get().map(Vec::as_slice).unwrap_or(&[])
}

/// Reads the font folders now (tests; the panel uses [`installed_families`]).
pub fn read_families() -> Vec<String> {
    let mut files = Vec::new();
    for d in font_dirs() {
        walk(&d, 4, &mut files);
    }
    let mut out = Vec::new();
    for f in &files {
        families_in(f, &mut out);
    }
    out.sort_by_key(|f| f.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}
