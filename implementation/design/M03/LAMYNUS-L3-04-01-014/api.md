# LAMYNUS-L3-04-01-014 API

- `lamynus_app::session::transform::SMART_FLOW_PULLDOWN` — the row constant (`LAMYNUS-TRANSFORM-015`)
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-015") -> &'static [Field]`
- `lamynus_core::deform::pulldown_from_target`
- `lamynus_core::model::FLOW_EXTENSION_SLOT` (`lamynus.flow`), registered in
  `model::extension_slot_known`
- `lamynus_core::transaction::Mutation::{Geometry, Placement, Extensions}`

The commit is one `TransactionRequest`, so the command is one Undo entry. Errors are typed
(`Missing`/`Invalid`). Owner L3: `LAMYNUS-L3-04-05-006`.
