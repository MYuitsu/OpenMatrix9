// SPDX-License-Identifier: LGPL-2.1-or-later
// Compile the viewport callback's own tests without the unrelated legacy
// in-library B-rep test fixtures.
pub use lamynus_app::{gpu_budget, session};
#[path = "../src/ui/gem_curve_gpu.rs"]
mod gem_curve_gpu;
