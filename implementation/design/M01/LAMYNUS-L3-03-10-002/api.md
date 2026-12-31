# LAMYNUS-L3-03-10-002 — Interactive Command Prompts

- Sources: `crates/lamynus-app/src/ui.rs, crates/lamynus-app/src/session.rs`
- Positive oracle: exact prompt visible for each awaited input
- Negative oracle: stale/cancelled prompt cannot accept later input
- Verification: command_state_machine 3 passed; command_feedback_adapter 5 passed
- Manual M01-UI review pending.
