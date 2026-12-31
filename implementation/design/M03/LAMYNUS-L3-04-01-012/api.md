# LAMYNUS-L3-04-01-012 API

- `lamynus_app::session::transform::SMART_FLOW_RIGID` — the row constant (`LAMYNUS-TRANSFORM-012`)
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-012") -> &'static [Field]`
- `lamynus_core::deform::rigid_flow`
- `lamynus_core::model::FLOW_EXTENSION_SLOT` (`lamynus.flow`), registered in
  `model::extension_slot_known`
- `lamynus_core::transaction::Mutation::{Geometry, Placement, Extensions}`

The commit is one `TransactionRequest`, so the command is one Undo entry. Errors are typed
(`Missing`/`Invalid`). Owner L3: `LAMYNUS-L3-04-05-003`.
