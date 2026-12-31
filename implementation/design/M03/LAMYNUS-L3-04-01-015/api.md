# LAMYNUS-L3-04-01-015 API

- `lamynus_app::session::transform::ROW_013` — the row constant
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-013") -> &'static [Field]`
- `lamynus_app::session::transform::handled_rows() -> Vec<&'static str>`
- `Controller::begin_transform(feature: &str) -> Result<()>`
- `Controller::submit_transform_text(text: &str) -> Option<Result<()>>`
- `Controller::commit_transform_mutations(name, targets, steps, copies) -> Result<()>`

Kernel owners used by this row: `curve_surface_ops.rs`, `surface_kernel.rs`, `transform_session.rs`.

The commit is one `TransactionRequest`: `Mutation::Placement` for an in-place row and
`Mutation::Insert` for every copy, so the whole row is a single Undo entry. Errors are typed
(`Missing`/`Invalid`/`Permission`/`Unsupported`); a refused value leaves the document and the
Undo journal untouched.
