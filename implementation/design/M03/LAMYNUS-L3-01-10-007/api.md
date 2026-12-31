# LAMYNUS-L3-01-10-007 — Offset Face And Thicken Shell API and frozen fixture

- **Owner:** `LAMYNUS-L2-01-10` (M03 boolean / fillet / shell operations)
- **Goal on record:** offset a face and thicken it into a shell/solid
- **Crate / adapter:** `crates/lamynus-kernel/src/editing.rs` over `crates/lamynus-kernel/src/editing_bridge.cpp`
- **Units:** millimetres and radians; tolerances are absolute millimetres
- **Evidence date:** 2026-10-22

## Frozen Rust API

- `pub fn thicken(shape: &Brep, thickness_mm: f64, deflection_mm: f64, limits: &Limits) -> Result<Brep, EditingError>`
- `pub fn offset_shape(shape: &Brep, distance_mm: f64, deflection_mm: f64, limits: &Limits) -> Result<Brep, EditingError>`

`EditingError` is the same typed contract as the creation owner: `Invalid(String)` for an
inadmissible input, `Budget(String)` for a measured budget, `Kernel(String)` for an OCCT failure
after admission, and `StaleHandle` is unused here.

## Input rules (rejected with `CreationError::Invalid`)

- thickness/distance must be finite and non-zero
- thicken requires a face or shell, not an existing solid
- an offset must preserve the input face count

## Behaviour

BRepOffsetAPI_MakeThickSolid::MakeThickSolidBySimple thickens one side into a closed solid; BRepOffsetAPI_MakeOffsetShape::PerformBySimple offsets the surface.

## Positive fixture and measured oracle

- planar 10×20 face thickened 2 mm: 400 mm³ closed solid, thickness 2 mm
- planar face offset 2 mm: still one 200 mm² face, plane shifted by 2 mm

| measured key | observed on this checkout | admitted tolerance |
|---|---:|---|
| `thicken_volume_mm3` | 400.000000000000 | 1e-5 |
| `offset_area_mm2` | 200.000000000000 | 1e-6 |

The measured line is produced by
`cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_10 m03_01_10_receipt -- --exact --nocapture`
and the same values are asserted by the focused test `m03_01_10_007`.

## Negative fixture

- zero thickness is refused
- zero offset is refused
- thickening a solid is refused

A refusal returns before a `Brep` exists; an input body is an immutable value and is never mutated
by a failed operation.

## Ownership, selection and budgets

- Every call is one synchronous complete operation; no `TopoDS_Shape` or OCCT handle crosses into safe Rust.
- Faces and edges are selected by index into the canonical OCCT map order, which is also the order of
  the published `faces`/`edges` in `Brep::display`. `edge_endpoints` is a display-derived selection helper.
- The snapshot sink copies bounded arrays; source, points, nodes and bytes are checked against `Limits`.
- Boolean empty results are `BooleanOutcome::Empty`, not a zero-face body.

## Source decision

`ADD`: the editing adapter is new code against pinned OCCT 8.0.1. QymCAD's boolean/blend/shell asks
are a different typed façade over its own C ABI; no code is reused. See `source_crosswalk.json`.

## Artefact hashes (sha256, this checkout)

| file | sha256 |
|---|---|
| `crates/lamynus-kernel/src/editing.rs` | `9b93d9eff62bfdb583d5682d7da17d59ba1315fd8ef968be405e30332a9dad7c` |
| `crates/lamynus-kernel/src/editing_bridge.cpp` | `4d4929e3abd6b9617abd6cd593dd41bba897b3193a2be168cea197165e471a15` |
| `crates/lamynus-kernel/src/brep_snapshot.hxx` | `b50814193b7b3570a083b2f23f357834ef3f2b6c3e43f5ffcfd955ed7a674e22` |
| `crates/lamynus-kernel/src/brep_bridge.cpp` | `7bbb18de9f292ec227a5679b1349191dbf99271bab6bf0b95ed2bd43b1199fab` |
| `crates/lamynus-kernel/src/creation.rs` | `ce667d2def700b370fa2a20307fbb63039959b250d37c6cff299aa23410882a3` |
| `crates/lamynus-kernel/src/brep.rs` | `1700c7e0271399b8dd2f3a50d776f3680e20cb34103acc1ec8fbc807b63e19d8` |
| `crates/lamynus-kernel/src/lib.rs` | `fe8e7ed68cb107c3242c47748cf242500aa8f3a21370a184e31c4b5b075ea0ee` |
| `crates/lamynus-kernel/build.rs` | `e73df94ed7ad1d336ce5cb1c421b9192cdb110f9a28bcaaf87dd7535c7066c3a` |
| `crates/lamynus-kernel/tests/l2_01_10.rs` | `e6260dd45c8c41c37d5ef654eb6da7b424f0deea6e052fbf13f796b2155c5e03` |

## Receipts

- focused: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_10 m03_01_10_007 -- --exact`
- regression: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_10`
- crate suite: `cargo test -p lamynus-kernel --features 3dm-brep`
- clippy: `cargo clippy -p lamynus-kernel --features 3dm-brep --all-targets -- -D warnings`
- format: `cargo fmt --all -- --check`
