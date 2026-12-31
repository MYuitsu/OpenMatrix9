# LAMYNUS-L3-04-01-031 API

- `lamynus_app::session::transform::SCALE_BY_PLANE` — feature id constant
- `lamynus_app::session::transform::fields("LAMYNUS-TRANSFORM-031") -> &'static [Field]`
- `Controller::begin_transform(feature: &str) -> Result<()>`
- `Controller::accept_transform_point(pending, point: Point3) -> Result<()>`
- `Controller::submit_transform_text(text: &str) -> Option<Result<()>>`
- `lamynus_app::transform_menu::by_feature` / `by_command` / `by_label`

Kernel owners used by this row: `lamynus_core::gumball` (scale/rotate/array) and
`lamynus_core::transform_session` (align solve). The commit is one `TransactionRequest` of
`Mutation::Placement` (in place) or `Mutation::Insert` (array copies).

Errors are typed (`Missing`/`Invalid`/`Permission`/`Unsupported`); a refused value leaves
the document and the Undo journal untouched.
