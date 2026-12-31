use lamynus_core::{budget::Limits, gem::{GemInstance, GemSpec},
    gem_pave::{AzureParams, pave_azure_body, pave_azures}};

#[test]
fn zero_depth_builds_closed_round_and_hexagonal_cutters() {
    let gem = GemInstance::at(GemSpec::round(2.0, 1.3).unwrap(), [0.0, 0.0, 0.0]).unwrap();
    for hexagonal in [false, true] {
        for through in [75.0, 100.0] {
            let mut params = AzureParams::new().unwrap();
            params.azure_depth_mm = 0.0;
            params.through_hole_percent = through;
            params.hexagonal = hexagonal;
            let plan = pave_azures(std::slice::from_ref(&gem), &params).unwrap();
            let body = pave_azure_body(&plan.azures[0], &gem).unwrap();
            body.validate(&Limits::default()).unwrap();
            lamynus_core::settings::inspect_oriented_solid(&body).unwrap();
        }
    }
}
