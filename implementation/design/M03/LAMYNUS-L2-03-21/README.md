# LAMYNUS-L2-03-21 — Model-space annotations

Owns thirteen existing Measure catalog commands, now implemented in one typed Rust owner.
The L3 records map their original ids/icons and aliases; L4 records separate model, UI and acceptance scope.

- Contract: `implementation/design/M03/measure-completion-20261026/ANNOTATION-CONTRACT.md`
- Model: `crates/lamynus-core/src/annotation.rs`; session: `crates/lamynus-app/src/session/annotation.rs`
- Tests: `crates/lamynus-app/tests/annotation.rs`, `annotation_ui.rs`
- Evidence and limitations: `docs/validation/2026-10-26-measure-completion/README.md`

Eight semantic tests and three separate UI-frame tests cover values, all thirteen bindings, creation/edit,
style/recenter, Unicode, preview/Cancel, identity, atomic Undo/Redo, disconnected strokes and native Lamynus archive.
Native desktop replay and M03-UI human signature remain open. Rhino dimension/style/layout interchange
is a separate open owner, not proven by a versioned Lamynus extension. Session defaults do not persist as document styles.
