# LAMYNUS-L3-04-01-029 API

- `lamynus_app::session::transform::ROW_029` — the row constant
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-029") -> &'static [Field]`
- `lamynus_core::deform::flow_along_curve(source, target, geometry, placement, limits)`
- `lamynus_core::deform::flow_along_surface(source, target, geometry, placement, limits)`
- `lamynus_core::deform::splop(surface, geometry, placement, limits)`

Kernel owners used by this row: `deform.rs`, `curve_surface_ops.rs`.

The commit is one `TransactionRequest` of `Mutation::Geometry`, so the row is one Undo entry
and the object keeps its placement. Errors are typed
(`Missing`/`Invalid`/`Permission`/`Unsupported`).
