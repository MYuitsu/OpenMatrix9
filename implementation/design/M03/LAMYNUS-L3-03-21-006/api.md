# LAMYNUS-L3-03-21-006 API

- `lamynus_app::session::annotation::FEATURES[5]` — `LAMYNUS-MEASURE-010`
- `Controller::begin_annotation("LAMYNUS-MEASURE-010")`, `accept_annotation_point`, `submit_annotation_text`
- `Pending::prompt()` — the documented question sequence above
- `lamynus_core::annotation::{Annotation, Kind, layout, SLOT}`
- `lamynus_core::transaction::Mutation::Extensions` — the annotation lives in its `annotation` slot

One command is one `TransactionRequest`, hence one Undo entry. Errors are typed
(`Invalid`/`Permission`).
