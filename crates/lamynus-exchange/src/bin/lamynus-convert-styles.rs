// SPDX-License-Identifier: LGPL-2.1-or-later
//! Convert a local directory of `.mss` files to provenance-marked `.lamstyle`.
use std::{io::Write, path::{Path, PathBuf}};
use lamynus_core::budget::Limits;

fn convert_tree(source: &Path, destination: &Path, limits: &Limits, visited: &mut u64, count: &mut u64) -> Result<(), String> {
    for entry in std::fs::read_dir(source).map_err(|e| e.to_string())? {
        *visited = visited.checked_add(1).ok_or("directory count overflow")?;
        if *visited > limits.max_nodes { return Err("style directory limit".into()); }
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() { continue; }
        if kind.is_dir() {
            let target = destination.join(entry.file_name());
            match std::fs::create_dir(&target) {
                Ok(()) => {},
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    let metadata = std::fs::symlink_metadata(&target).map_err(|e| e.to_string())?;
                    if !metadata.is_dir() || metadata.file_type().is_symlink() { return Err("unsafe destination directory".into()); }
                }
                Err(error) => return Err(error.to_string()),
            }
            convert_tree(&entry.path(), &target, limits, visited, count)?;
        } else if kind.is_file() && entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mss")) {
            let input = lamynus_archive::read_bounded_file(&entry.path(), limits).map_err(|e| format!("{}: {e:?}", entry.path().display()))?;
            let output = lamynus_exchange::lamynus_style::convert_matrix_style(&input, limits)
                .map_err(|e| format!("{}: {e:?}", entry.path().display()))?;
            let check = lamynus_exchange::lamynus_style::read_converted_style(&output, limits).map_err(|e| format!("{e:?}"))?;
            if check.write(limits).map_err(|e| format!("{e:?}"))? != input { return Err("style verification failed".into()); }
            let target = destination.join(entry.file_name()).with_extension("lamstyle");
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&target)
                .map_err(|e| format!("{}: {e}", target.display()))?;
            if let Err(error) = file.write_all(&output).and_then(|_| file.flush()) {
                drop(file); let _ = std::fs::remove_file(&target); return Err(error.to_string());
            }
            *count += 1;
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let source = PathBuf::from(args.next().ok_or("usage: lamynus-convert-styles SOURCE_DIRECTORY DESTINATION_DIRECTORY")?);
    let destination = PathBuf::from(args.next().ok_or("missing destination directory")?);
    if args.next().is_some() { return Err("unexpected argument".into()); }
    let metadata = std::fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() { return Err("invalid source directory".into()); }
    match std::fs::create_dir(&destination) {
        Ok(()) => {},
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let metadata = std::fs::symlink_metadata(&destination).map_err(|e| e.to_string())?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() { return Err("invalid destination directory".into()); }
        }
        Err(error) => return Err(error.to_string()),
    }
    let source = source.canonicalize().map_err(|e| e.to_string())?;
    let destination = destination.canonicalize().map_err(|e| e.to_string())?;
    if destination.starts_with(&source) || source.starts_with(&destination) { return Err("source and destination must be separate".into()); }
    let (mut visited, mut count) = (0, 0);
    convert_tree(&source, &destination, &Limits::default(), &mut visited, &mut count)?;
    println!("Converted {count} styles. Converted data retains its source provenance and rights.");
    Ok(())
}
