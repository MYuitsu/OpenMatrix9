# LAMYNUS-L3-01-11-008 — Array Bake Vs Instance Policy API and frozen fixture

- **Owner:** `LAMYNUS-L2-01-11` (M03 transforms and pattern operations)
- **Goal on record:** bake or instance a pattern with one shared definition
- **Crate / adapter:** `crates/lamynus-kernel/src/transform_ops.rs` over `crates/lamynus-kernel/src/transform_bridge.cpp`
- **Units:** millimetres and radians
- **Evidence date:** 2026-10-22

## Frozen Rust API

- `pub enum PatternMode { Instance, Bake }`
- `pub struct Pattern { definition: Brep, placements: Vec<Transform> }`
- `pub enum PatternResult { Instanced(Pattern), Baked(Vec<Brep>) }`
- `pub fn apply_pattern(definition: &Brep, placements: &[Transform], mode: PatternMode, deflection_mm: f64, limits: &Limits) -> Result<PatternResult, TransformError>`

`TransformError` is the shared typed contract (`CreationError`): `Invalid(String)` for an
inadmissible input, `Budget(String)` for a measured budget, `Kernel(String)` for an OCCT failure
after admission.

## Input rules (rejected with `CreationError::Invalid`)

- at least one placement and at most MAX_PATTERN_INSTANCES
- every placement is validated before any body is transformed (no partial bake)
- instance mode stores one definition; bake mode returns one independent body per placement

## Behaviour

Instance mode is a definition plus placements, so the geometry is not duplicated. Bake mode transforms a copy per placement, producing independent canonical B-Reps.

## Positive fixture and measured oracle

- two instances: one definition, two placements
- bake: two independent bodies with bounds x 0..10 and 10..20, both volume 1000 mm³

| measured key | observed on this checkout | admitted tolerance |
|---|---:|---|
| `bake_instance_definitions` | 1.000000000000 | exact |
| `bake_bodies` | 2.000000000000 | exact |

The measured line is produced by
`cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_11 m03_01_11_receipt -- --exact --nocapture`
and the same values are asserted by the focused test `m03_01_11_008`.

## Negative fixture

- empty placements
- a singular placement reference

A refusal returns before a `Brep` or `PlacementFrame` exists; an input body is an immutable value
and is never mutated by a failed operation.

## Ownership, budgets and determinism

- Every body transform is one synchronous complete operation; no `TopoDS_Shape` or OCCT handle
  crosses into safe Rust.
- Matrix validation (finite, affine last row, non-singular determinant) happens before the native
  call; handedness is reported and a negative determinant is repaired by the adapter.
- Patterns validate every placement before transforming anything; instance mode stores one
  definition, bake mode one independent body per placement.
- The snapshot sink copies bounded arrays; source, points, nodes and bytes are checked against
  `Limits`.

## Source decision

`ADD`: the matrix/frame/pattern service is new safe Rust and the B-Rep application is a new OCCT
8.0.1 adapter. QymCAD exposes typed transform/copy asks over its own C ABI and has no placement
policy service; no code is reused. See `source_crosswalk.json`.

## Artefact hashes (sha256, this checkout)

| file | sha256 |
|---|---|
| `crates/lamynus-kernel/src/transform_ops.rs` | `9c8ccb954884f360dfacf84d2712777ae73b308ee4a87af1a2ab8ffd4e6202ef` |
| `crates/lamynus-kernel/src/transform_bridge.cpp` | `de6c911826366c34c952d06b02556d951f91b6f7aeda6986a73b6cc0e7724426` |
| `crates/lamynus-kernel/src/brep_snapshot.hxx` | `b50814193b7b3570a083b2f23f357834ef3f2b6c3e43f5ffcfd955ed7a674e22` |
| `crates/lamynus-kernel/src/brep.rs` | `1700c7e0271399b8dd2f3a50d776f3680e20cb34103acc1ec8fbc807b63e19d8` |
| `crates/lamynus-kernel/src/creation.rs` | `7f2e2dc0849d9497d9b202bdd23332989091ee2e8224a04ebfc8be1beb2a5e0f` |
| `crates/lamynus-kernel/src/lib.rs` | `7814f004c9b8d52a950045bc6108abe9c69315991864a3d9716f885cc836e529` |
| `crates/lamynus-kernel/build.rs` | `b54fb898bd16d7911b2ed44e77141a18e5f32f52e06c9d654f1a125281fc861b` |
| `crates/lamynus-kernel/tests/l2_01_11.rs` | `d445023fb216df271171b9548180f051eb3fccf8a7bcfb2332faa246c1335034` |

## Receipts

- focused: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_11 m03_01_11_008 -- --exact`
- regression: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_11`
- crate suite: `cargo test -p lamynus-kernel --features 3dm-brep`
- clippy: `cargo clippy -p lamynus-kernel --features 3dm-brep --all-targets -- -D warnings`
- format: `cargo fmt --all -- --check`
