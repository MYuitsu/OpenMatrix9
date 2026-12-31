# LAMYNUS-L3-03-21-009 API

- `lamynus_app::session::annotation::FEATURES[8]` — `LAMYNUS-MEASURE-013`
- `Controller::begin_annotation("LAMYNUS-MEASURE-013")`, `accept_annotation_point`, `submit_annotation_text`
- `Pending::prompt()` — the documented question sequence above
- `lamynus_core::annotation::{Annotation, Kind, layout, SLOT}`
- `lamynus_core::transaction::Mutation::Extensions` — the annotation lives in its `annotation` slot

One command is one `TransactionRequest`, hence one Undo entry. Errors are typed
(`Invalid`/`Permission`).
