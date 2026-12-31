# LAMYNUS-L3-01-09-009 — General Profile To B-Rep Adapter API and frozen fixture

- **Owner:** `LAMYNUS-L2-01-09` (M03 geometry creation operations)
- **Goal on record:** normalize OCCT geometry results into document entities
- **Crate / adapter:** `crates/lamynus-kernel/src/creation.rs` over `crates/lamynus-kernel/src/creation_bridge.cpp`
- **Units:** millimetres and radians; tolerances are absolute millimetres
- **Evidence date:** 2026-10-22

## Frozen Rust API

- `pub fn profile_to_brep(profile: &Profile, deflection_mm: f64, limits: &Limits) -> Result<Brep, CreationError>`
- `pub struct CreationSession { ... }`
- `pub fn CreationSession::build_profile(&mut self, profile: &Profile) -> Result<KernelHandle, CreationError>`
- `pub fn CreationSession::body(&self, handle: KernelHandle) -> Result<&Brep, CreationError>`
- `pub fn CreationSession::release(&mut self, handle: KernelHandle) -> Result<Brep, CreationError>`
- `pub fn CreationSession::names(&self, handle: KernelHandle) -> Result<Vec<EntityName>, CreationError>`

`CreationError` is the typed refusal contract: `Invalid(String)` for an inadmissible input,
`Budget(String)` for a measured budget, `Kernel(String)` for an adapter failure after admission,
and `StaleHandle` for a released body handle.

## Input rules (rejected with `CreationError::Invalid`)

- the profile must be closed, simple, planar and non-degenerate
- a refused build publishes no body
- a released handle is stale; the slot's next body is never reachable through the old handle

## Behaviour

One closed profile becomes one owned exact face. The session stores bodies in a generational handle store and publishes per-snapshot names (face[i], edge[i], vertex[i]) with UUIDs; no native pointer crosses into the document.

## Positive fixture and measured oracle

- 10×20 profile: face area 200 mm²
- names contain faces/edges/vertices, each with a unique UUID
- release then body/release returns StaleHandle; a rebuilt body does not resurrect the old handle

| measured key | observed on this checkout | admitted tolerance |
|---|---:|---|
| `profile_face_area_mm2` | 200.000000000000 | 1e-6 |

The measured line is produced by
`cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_09 m03_01_09_receipt -- --exact --nocapture`
and the same values are asserted by the focused test `m03_01_09_009`.

## Negative fixture

- collinear three-point profile is refused
- a refused primitive build leaves the session empty
- released handle reuse is refused as stale

A refusal returns before a `Brep` exists, so no body is published and no document/Undo state is
partially written. A `CreationSession` keeps `live()` unchanged when a build is refused.

## Ownership, budget and cancellation

- Every call is one synchronous complete operation; no `TopoDS_Shape` or OCCT handle crosses into safe Rust.
- The snapshot sink copies bounded arrays; source, points, nodes and bytes are checked against `Limits`.
- `CreationSession` owns bodies in a generational `HandleStore`, so a released handle can never alias a
  replacement body.
- `KernelError::Cancelled`/`BudgetExceeded` map to the typed creation error; the document transaction
  owner opens and commits only after a successful `Result`.

## Source decision

`ADD`: the construction adapter is new code against pinned OCCT 8.0.1. QymCAD `shape/build.rs`
is a thin C ABI wrapper and its role naming is not reused; see `source_crosswalk.json`.

## Artefact hashes (sha256, this checkout)

| file | sha256 |
|---|---|
| `crates/lamynus-kernel/src/creation.rs` | `c0918492dca0b8501935993ca88749abb7e6b30155f092de5ebd5c8ed4f6125d` |
| `crates/lamynus-kernel/src/creation_bridge.cpp` | `7b76f4cd2ec9a8980d60fbfc10e6636af89ab028e0e7a6bd162d452ed047c087` |
| `crates/lamynus-kernel/src/brep_snapshot.hxx` | `b50814193b7b3570a083b2f23f357834ef3f2b6c3e43f5ffcfd955ed7a674e22` |
| `crates/lamynus-kernel/src/brep_bridge.cpp` | `ecbd075b984ad191e6e4cc05266d9bfb9b9cf5417fd215d8f97fc69406c67c45` |
| `crates/lamynus-kernel/src/brep.rs` | `033ce1d32c96ac80c576385b6e0ef9cac873596cee31bdd86196e817a00a3485` |
| `crates/lamynus-kernel/src/lib.rs` | `d34a22f00c00bc0711b2a013dbbbaf8cdfff717dec6a9176e547665fa1f842fe` |
| `crates/lamynus-kernel/build.rs` | `553749365b799c942ee3bc25ec134b934739e7b9d329cb2f50c89a9210033197` |
| `crates/lamynus-kernel/tests/l2_01_09.rs` | `7957036d2766ee1090d84fd0f3039d52d4198034cf2898755a82933ebdd9dc43` |

## Receipts

- focused: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_09 m03_01_09_009 -- --exact`
- regression: `cargo test -p lamynus-kernel --features 3dm-brep --test l2_01_09`
- crate suite: `cargo test -p lamynus-kernel --features 3dm-brep`
- clippy: `cargo clippy -p lamynus-kernel --features 3dm-brep --all-targets -- -D warnings`
- format: `cargo fmt --all -- --check`
