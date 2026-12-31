# LAMYNUS-L3-04-01-021 API

- `lamynus_app::session::transform::021` — the row constant (`LAMYNUS-TRANSFORM-022`)
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-022") -> &'static [Field]`
- `lamynus_core::cage::{box_corners, box_cage, cage_from_corners, box_mesh, mesh_corners,
  displacement, capture_parameters}`
- `lamynus_core::cage::Cage::{invert, corners, with_corner, evaluate}`
- `lamynus_core::model::CAGE_EXTENSION_SLOT` (`lamynus.cage`), registered in
  `model::extension_slot_known`
- `lamynus_core::transaction::Mutation::{Insert, Extensions, Geometry}`

The commit is one `TransactionRequest`, so the command is one Undo entry. Errors are typed
(`Missing`/`Invalid`/`Unsupported`).
