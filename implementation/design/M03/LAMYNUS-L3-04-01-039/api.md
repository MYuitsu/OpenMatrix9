# LAMYNUS-L3-04-01-039 API

- `lamynus_app::session::transform::MOVE_UVN` — the row constant
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-039") -> &'static [Field]`
- `lamynus_core::deform::move_uvn(surface, normal_offset, u_offset, v_offset, limits) -> Result<NurbsSurface>`
- `lamynus_core::surface_kernel::{greville_parameter, derivatives}`

The commit is one `TransactionRequest` of `Mutation::Geometry` per selected surface, so the
command is one Undo entry and the object keeps its placement. Errors are typed
(`Missing`/`Invalid`).
