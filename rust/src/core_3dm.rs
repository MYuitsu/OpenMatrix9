//! LAMYNUS-FILE-012: policy for CAD-preserving Rhino 5 archive exchange.
use std::ffi::CStr;
pub const ICONS: [&str; 7] = [
    "FileImport3dm",
    "FileExport3dm",
    "FileCopy3dm",
    "FilePaste3dm",
    "FileCopySession3dm",
    "FileExportSession3dm",
    "FileExportLayerSelection3dm",
];
pub fn command(icon: &str) -> Option<&'static str> {
    match icon {
        "FileImport3dm" => Some("Import3dm"),
        "FileExport3dm" => Some("Export3dm"),
        "FileCopy3dm" => Some("Copy3dm"),
        "FilePaste3dm" => Some("Paste3dm"),
        "FileCopySession3dm" => Some("CopySession3dm"),
        "FileExportSession3dm" => Some("ExportSession3dm"),
        "FileExportLayerSelection3dm" => Some("ExportLayerSelection3dm"),
        _ => None,
    }
}
pub fn caption(icon: &str) -> Option<&'static str> {
    match icon {
        "FileImport3dm" => Some("Import 3DM..."),
        "FileExport3dm" => Some("Export Selected 3DM..."),
        "FileCopy3dm" => Some("Copy Rhino Geometry"),
        "FilePaste3dm" => Some("Paste Rhino Geometry"),
        "FileCopySession3dm" => Some("Copy Session 3DM"),
        "FileExportSession3dm" => Some("Export Session 3DM..."),
        "FileExportLayerSelection3dm" => Some("Export Selected with Layers 3DM..."),
        _ => None,
    }
}
pub fn scale(unit_mm: f64, override_mm: f64) -> f64 {
    let value = if unit_mm.is_finite() && unit_mm > 0.0 {
        unit_mm
    } else {
        override_mm
    };
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn lamynus_3dm_scale(unit_mm: f64, override_mm: f64) -> f64 {
    scale(unit_mm, override_mm)
}
#[unsafe(no_mangle)]
pub extern "C" fn lamynus_3dm_operation(index: usize) -> u32 {
    let p = crate::ffi::lamynus_command_id(index);
    if p.is_null() {
        return 0;
    }
    match unsafe { CStr::from_ptr(p) }.to_bytes() {
        b"Import3dm" => 1,
        b"Export3dm" => 2,
        b"Copy3dm" => 3,
        b"Paste3dm" => 4,
        b"CopySession3dm" => 5,
        b"ExportSession3dm" => 6,
        b"ExportLayerSelection3dm" => 7,
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn lamynus_3dm_type_supported(kind: u32) -> bool {
    (1..=5).contains(&kind)
}
