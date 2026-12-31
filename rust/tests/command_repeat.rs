use lamynus_rust::ffi::{
    lamynus_command_count, lamynus_command_icon, lamynus_command_repeat_candidate, lamynus_command_repeatable,
    lamynus_sidebar_history_command, lamynus_sidebar_record_execution,
};
use std::ffi::CStr;

fn command(name: &str) -> usize {
    (0..lamynus_command_count())
        .find(|&i| unsafe { CStr::from_ptr(lamynus_command_icon(i)) }.to_bytes() == name.as_bytes())
        .unwrap_or_else(|| panic!("Missing test command {name}"))
}

#[test]
fn repeat_keeps_successful_supported_command_separate_from_transcript_and_nonrepeatable_success() {
    let line = command("CurveLineSingleLine");
    let circle = command("CurveCircleCenterRadius");
    let undo = command("Undo");
    assert_eq!(lamynus_command_repeat_candidate(), usize::MAX);
    lamynus_sidebar_record_execution(line, false);
    assert_eq!(lamynus_command_repeat_candidate(), usize::MAX);
    lamynus_sidebar_record_execution(line, true);
    assert_eq!(lamynus_command_repeat_candidate(), line);
    lamynus_sidebar_record_execution(circle, false);
    assert_eq!(lamynus_command_repeat_candidate(), line);
    lamynus_sidebar_record_execution(undo, true);
    assert_eq!(lamynus_sidebar_history_command(0), undo);
    assert_eq!(lamynus_command_repeat_candidate(), line);
    for name in ["Undo", "Redo", "Delete", "ToolsObjectSnapEnd"] {
        assert!(!lamynus_command_repeatable(command(name)), "{name}");
    }
    lamynus_sidebar_record_execution(circle, true);
    assert_eq!(lamynus_command_repeat_candidate(), circle);
    assert!(!lamynus_command_repeatable(usize::MAX));
}
