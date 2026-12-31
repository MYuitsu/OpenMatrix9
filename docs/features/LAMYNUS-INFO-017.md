> **Current target: specs v2 (2026-10-13).** [LAMYNUS-INFO-017](../../Lamynus_Codex_Spec_v2/specs/01-core/lamynus-info-017-matrix-history-record.md)
> Use standalone Lamynus and Matrix9 UI contract for new work. The record below is legacy FreeCAD/source evidence; its v1 links, native passes and host limitations do not certify the new runtime.

# LAMYNUS-INFO-017 — Matrix History Record

Source engineering contract: specs/01-core/lamynus-info-017-matrix-history-record.md in Spec v1.

Implemented slice, RCORE-09 policy revision (2026-10-09): Record controls new
supported History links. Existing recorded descendants continue updating while
Update is On; turning Record On does not retrofit snapshot outputs.
The [native History contract](history-native-contract.md) documents command
routes, defaults, ownership, transactions, ordinary Edit detach behavior and limits.

Status: partially_implemented; validated_supported_slice (2026-10-09).
Fixtures: rust/tests/history_graph.rs and tests/history_smoke.FCMacro.
Native SDK History83/83 and latest cold restore4/4 pass;
see the [validation record](../validation/2026-10-09-edit-history-special-types.md).
No full Matrix History compatibility is claimed.
Current evidence and remaining work are in the [live ledger](../lamynus-progress.json).
