use lamynus_rust::solid::*;

#[test]
fn publication_token_rejects_same_kind_restart_and_cancel() {
    lamynus_solid_cancel();
    let inactive = lamynus_solid_generation();
    unsafe { assert!(lamynus_solid_start(c"Box".as_ptr())); }
    let original = lamynus_solid_generation();
    assert!(original > inactive);
    unsafe { assert!(lamynus_solid_start(c"Box".as_ptr())); }
    let restarted = lamynus_solid_generation();
    assert!(restarted > original, "same-kind replacement must invalidate old publication");
    unsafe { assert!(!lamynus_solid_start(c"invalid command".as_ptr())); }
    assert_eq!(lamynus_solid_generation(), restarted, "rejected start leaves the live request alone");
    unsafe { assert_eq!(lamynus_solid_input(c"Cancel".as_ptr()), 3); }
    let cancelled = lamynus_solid_generation();
    assert!(cancelled > restarted, "direct Rust cancellation invalidates publication");
    unsafe { assert!(lamynus_solid_start(c"Sphere".as_ptr())); }
    assert!(lamynus_solid_generation() > cancelled);
    let sphere = lamynus_solid_generation();
    lamynus_solid_cancel();
    assert!(lamynus_solid_generation() > sphere);
    assert_eq!(lamynus_solid_phase(), 0);
}
