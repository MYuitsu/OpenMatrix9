// SPDX-License-Identifier: LGPL-2.1-or-later
//! Cancellation invalidates publication tokens even when no Curve replaces it.
use lamynus_rust::curve::CurveSession;
use std::ffi::{CString,c_char};
unsafe extern "C" {
    fn lamynus_curve_start(text:*const c_char)->bool;
    fn lamynus_curve_input(text:*const c_char)->u32;
    fn lamynus_curve_generation()->u64;
    fn lamynus_curve_cancel();
}
#[test]
fn explicit_and_input_cancellation_retire_the_original_publication_generation(){
    // One test owns this executable's process-global command state.
    let name=CString::new("Line").unwrap();let cancel=CString::new("Cancel").unwrap();
    let mut reference=CurveSession::default();reference.start("Line").unwrap();
    let (explicit,input)=unsafe{
        assert!(lamynus_curve_start(name.as_ptr()));let first=lamynus_curve_generation();
        lamynus_curve_cancel();let explicit=lamynus_curve_generation()!=first;
        assert!(lamynus_curve_start(name.as_ptr()));let second=lamynus_curve_generation();
        assert_eq!(lamynus_curve_input(cancel.as_ptr()),3);let input=lamynus_curve_generation()!=second;
        lamynus_curve_cancel();(explicit,input)
    };
    assert_eq!((explicit,input),(true,true),"both cancellation entrypoints must invalidate the old publication token");
}
