use lamynus_rust::ffi::*;
use std::ffi::CStr;
#[test]
fn lamynus_curve_003_009_require_document_write_permission() {
    for name in ["InterpCrv", "Rebuild", "Rectangle", "Circle", "Ellipse"] {
        let index = (0..lamynus_command_count())
            .find(|&i| {
                unsafe { CStr::from_ptr(lamynus_command_id(i)) }
                    .to_str()
                    .unwrap()
                    == name
            })
            .unwrap();
        assert_eq!(
            lamynus_command_permissions(index) & 1,
            1,
            "{name} alters the document"
        );
    }
}
