// SPDX-License-Identifier: LGPL-2.1-or-later
//! Print registered Curve menu prompts, including commands requiring preselection.
use lamynus_app::{
    curve_menu::{self, BINDINGS},
    session::{Controller, InvocationOrigin},
};
use lamynus_core::{budget::Limits, model::Document};

#[test]
fn dump_curve_prompts() {
    let mut c = Controller::new(
        Document::with_template_tolerance("curve audit"),
        Limits::default(),
    )
    .unwrap();
    let mut visited = 0;
    for row in BINDINGS.iter().filter(|r| r.enabled()) {
        assert_eq!(
            curve_menu::by_label(row.label).unwrap().feature,
            row.feature
        );
        let result = c.dispatch(row.feature, InvocationOrigin::Menu);
        eprintln!(
            "{} {:?} {} {:?}",
            row.feature,
            result,
            c.prompt(),
            c.addon_session().map(|s| s.tokens(c.tr()))
        );
        c.cancel();
        visited += 1;
    }
    assert!(visited > 0);
}
