# LAMYNUS-L3-02-05-001 — Sweep1 Sweep2 And Profile Sweep Workflows API and frozen fixture

- **Owner:** `LAMYNUS-L2-02-05` (M03 05-febe-freeform-surface-modeling)
- **Goal on record:** select rails and cross sections for sweep surfaces
- **Owner crates:** `crates/lamynus-core` (portable NURBS surface services), `crates/lamynus-kernel` (exact OCCT B-Rep)
- **Units:** canonical millimetres and radians
- **Evidence date:** 2026-10-22

## Frozen Rust API

- `lamynus_core::surface_kernel::{sweep1, sweep2, path_frames, arc_length_stations, Sweep2Options}`
- `lamynus_kernel::creation::{sweep1, sweep2}` (exact B-Rep publication)

## Input rules (typed refusal, no guessed value)

- a profile is carried rigidly by rotation-minimizing frames along the rail
- sweep2 keeps the profile in contact with both rails; maintain-height is explicit
- closed rails, profile/rail sample counts and degree above three are refused by name

## Behaviour

The portable kernel samples the profile and the rail, builds rotation-minimizing frames, interpolates the profile coordinates in a NURBS surface and validates it. The OCCT adapter publishes the same sweep as an exact B-Rep.

## Positive fixture and measured oracle

- circle r=2 swept along a 10 mm straight rail keeps radius 2 at every station
- sweep2 rails from width 5 to 9 mm keep both boundaries in contact
- maintain-height preserves the 2 mm crown (OFF gives 3.6 mm)

| measured key | observed on this checkout | admitted tolerance |
|---|---|---|
| `sweep1_radius_mm` | `2.0` | `exact` |
| `sweep1_height_mm` | `10.0` | `exact` |
| `sweep2_rail_a` | `[0.0, 0.0, 10.0]` | `exact` |
| `sweep2_rail_b_at_v1` | `[9.0, 0.0, 10.0]` | `exact` |

## Negative fixture

- too few profile or rail samples are refused
- a degenerate rail has no frame
- degree 4, closed rails and a profile not spanning the rails are refused

## Ownership, budget and cancellation

- Safe Rust owns the NURBS control structure, UV loops, validation and measured deviation; C++ is limited to the OCCT construction/edit call and exception containment.
- Every constructor returns a validated surface or a typed error; a refused input publishes nothing.
- Grid/sample counts, degree bounds and loop membership are checked before allocation; no partial result is returned.

## Source decision

`ADD`: QymCAD exposes OCCT shape C ABI calls and profile naming only, not a portable NURBS surface workflow. The local module is new Rust code; see `source_crosswalk.json`.

## Artefact hashes (sha256, this checkout)

| file | sha256 |
|---|---|
| `crates/lamynus-core/src/surface_ops.rs` | `1c9a8cf3f4fde9da026a7c032c6f3c06976b593390c204bd4516250a8750b244` |
| `crates/lamynus-core/src/surface_kernel.rs` | `f6ee1938df7df299ba25e639c178c80c6e96c789c5e902af5b3406ace383ccc0` |
| `crates/lamynus-core/src/curve_build.rs` | `2b3194a5172953293d99d1f2086cde842b75ced4e000a65e69469367b9887c24` |
| `crates/lamynus-core/src/rhino_semantics.rs` | `9d98a59283cd252e7e0bfddd06d785e59907b3c32b5f904e797da950e49ea4cb` |
| `crates/lamynus-kernel/src/creation.rs` | `7f2e2dc0849d9497d9b202bdd23332989091ee2e8224a04ebfc8be1beb2a5e0f` |
| `crates/lamynus-kernel/src/editing.rs` | `9b93d9eff62bfdb583d5682d7da17d59ba1315fd8ef968be405e30332a9dad7c` |
| `crates/lamynus-core/tests/surface_ops.rs` | `d8ba5f44c8f8650670fb69f543f2a233ef2451bab9c1a20891310db2550405b5` |
| `crates/lamynus-kernel/tests/l2_02_05.rs` | `4a4543c0e07da00a96d2ec12eeffa4cd5ff8e1f512f2c33539ba6833cd581150` |
| `crates/lamynus-core/src/lib.rs` | `00e29902e540594acb83e75868329a30ae3a2c6f1cc16b3932b4024dd9b7ca15` |

## Receipts

- focused: `cargo test -p lamynus-core --test surface_ops <L3 filter> -- --nocapture` (logs in the evidence folder)
- regression: `cargo test -p lamynus-core --test surface_ops`; `cargo test -p lamynus-kernel --features 3dm-brep --test l2_02_05`; `cargo test -p lamynus-core --lib`; `cargo test -p lamynus-kernel --features 3dm-brep`
- clippy: `cargo clippy -p lamynus-core --test surface_ops -- -D warnings`; `cargo clippy -p lamynus-kernel --features 3dm-brep --test l2_02_05 -- -D warnings`
- format: `rustfmt --edition 2024 --check crates/lamynus-core/src/surface_ops.rs crates/lamynus-core/src/lib.rs crates/lamynus-core/tests/surface_ops.rs crates/lamynus-kernel/tests/l2_02_05.rs`
- public source: `python tools/public_source_audit.py` (exit 0)

## Deliberate limits

- The M03-UI rail/profile selection and preview workflow is not signed.
