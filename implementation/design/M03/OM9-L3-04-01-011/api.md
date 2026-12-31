# OM9-L3-04-01-011 API

- `lamynus_app::session::transform::SMART_FLOW` — the row constant (`OM9-TRANSFORM-011`)
- `lamynus_app::session::transform::fields("OM9-TRANSFORM-011") -> &'static [Field]`
- `lamynus_core::deform::flow_along_surface`
- `lamynus_core::model::FLOW_EXTENSION_SLOT` (`lamynus.flow`), registered in
  `model::extension_slot_known`
- `lamynus_core::transaction::Mutation::{Geometry, Placement, Extensions}`

The commit is one `TransactionRequest`, so the command is one Undo entry. Errors are typed
(`Missing`/`Invalid`). Owner L3: `OM9-L3-04-05-002`.
