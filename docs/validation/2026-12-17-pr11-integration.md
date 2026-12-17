# Builder and TSClay integration · 2026-12-17

## Scope and recovery

The integration combines the local snapshot at `b603a0d6b` with [PR 11](https://github.com/MYuitsu/OpenMatrix9/pull/11) at `6a6fa62bb`. Both parents are retained. The original local checkout was based on `6df5503fa`. The local backup branch is `codex/backup-pr11-local`. The pre-merge baseline ran 59 tests in `builder_commands` and `addon_session`, with seven opt-in cases skipped.

The package keeps the 16 built-in Builder commands, including MillWork, MillArea and MillWorkC, and supplies Bail Creator and Gallery through the add-on. TSClay owns the new cage tools. Legacy aliases route existing sessions to the bundled tools. The local Builder panel, rail workflow, profile controls, history, Tools, object library and MCP commands remain in the integration. No PR change to the feature-port skill is included.

## Local checks on Windows x64

Use the workspace target and `python tools/cargo_logged.py` with `-j 2` and a 16 MiB Rust test stack. Build the isolated restore and native BRep workers first and supply their SHA-256 values to the application tests with `test-fixtures`. Build the Matrix DLL separately after the application and load it in an isolated profile. Raw logs stay under `build/logs`.

| Check | Result |
| --- | --- |
| Builders, SubD, add-on host and settings tools | 127 passed |
| Matrix package manifest, catalog and assets | 6 passed |
| Gem cutter core and memory sampling | 7 and 6 passed |
| Kernel `l2_01_10` with `3dm-brep` | 98 passed, 4 ignored |
| Scene subobject picking | 8 passed |
| Headless viewport rendering | 4 passed sequentially. A parallel run stalled and was stopped. |
| Add-on sessions | 77 passed, 10 opt-in cases ignored by default. Five native DLL cases were run separately and all passed. |
| Pipe, Join, Builder panel and source capture | 68 passed, one diagnostic skipped on rerun with matching worker fingerprints. |
| Raised Band and gem cuts | 2 focused controller checks passed |
| Reopen and selection | The MCP gem project and 16 viewport reopen checks passed. |
| Builder and TSClay runtime | 18 Builder commands and 64 TSClay commands passed. Five further TSClay commands requested more input. |
| OM9 Live menu | 9 Python checks passed. The dispatch sweep returned 366 accepted commands and 12 preconditions. |

In the debug run, Enter took 41.2 s for Eternity, 15.7 s for Knot, 2.1 s for Bail Creator and 38.4 s for Gallery. These timings include concurrent validation work. Release performance remains unmeasured.

## Regression findings

- The new parallel tessellation path crashed the isolated BRep worker while reopening a saved gem project. Serial tessellation and the existing face-isocurve implementation are retained. The latter also avoids a surface menu regression.
- OCCT sewing can produce a closed shell with inward orientation. Absolute volume alone cannot establish which side is material. The native adapter now calls `BRepLib::OrientClosedSolid` on the assembled solid. Rust continues to own the command, document, validation and Undo. For the standard Raised Band, enter “OM”, choose −0.5 mm, use Update Text and Update Ring, then cut with both letters. The result must be one closed solid. Its volume must decrease by more than 0.5 mm³ and the loss cannot exceed the cutting tools' combined volume beyond the test tolerance.
- The memory refusal fixture requests 128 leases across four source objects, exceeding the optional cache that admission can reclaim. The same request must succeed in order after pressure is released. Refusal must leave the document, Undo and Redo intact.
- The native Sweep2 test uses the host platform and releases the controller before cleaning the temporary DLL directory.

## Remaining verification

The next manual pass should supply a stone for TSClayBezel, two openings for TSClayBridge, a loop edge for TSClayCreateIsocurves, an open edge for TSClayMerge and the axis for TSClayRevolve. Check the resulting geometry, Undo and reopen. AutoCheckMenu excludes the Hub, the gumball axis selector and the checker itself. Desktop gesture fidelity, physical Revo machining and full Matrix parity remain open. The Builder integration is partial in M04.
