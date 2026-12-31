# LAMYNUS-L3-04-01-008 API

- `lamynus_app::session::transform::ROW_007` — the row constant
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-007") -> &'static [Field]`
- `lamynus_app::session::transform::handled_rows() -> Vec<&'static str>`
- `Controller::begin_transform(feature: &str) -> Result<()>`
- `Controller::submit_transform_text(text: &str) -> Option<Result<()>>`
- `lamynus_core::deform::Deform` / `lamynus_core::deform::apply(deform, geometry, limits)`
- `lamynus_core::deform::apply_placed(deform, geometry, placement, limits)`

Kernel owners used by this row: `deform.rs`, `curve_ops.rs`.

The commit is one `TransactionRequest` of `Mutation::Geometry`, so the whole row is a single
Undo entry and the object keeps its placement: the map runs in world space and the result is
written back into the object's own frame. Errors are typed
(`Missing`/`Invalid`/`Permission`/`Unsupported`); a refused value leaves the document and the
Undo journal untouched.
