# LAMYNUS-L3-03-15-006 — Jobbag Restore And Insert

## Contract

- Sources: `crates/lamynus-app/src/session/jobbag.rs, crates/lamynus-app/src/project_manager.rs`
- Owner: `LAMYNUS-L2-03-15`
- Positive oracle: restore into one transaction with new IDs
- Negative oracle: repeated restore never collides
- Verification: project_manager 8 passed; project_manager_ui 3 passed
- Manual M01-UI review pending.
