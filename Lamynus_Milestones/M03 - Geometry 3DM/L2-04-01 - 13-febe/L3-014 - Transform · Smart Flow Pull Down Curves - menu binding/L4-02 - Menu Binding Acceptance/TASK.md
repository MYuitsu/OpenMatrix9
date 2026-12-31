{
  "schema_version": "lamynus.m08.l4.v1",
  "task_id": "LAMYNUS-L4-04-01-014-02",
  "parent_l3_id": "LAMYNUS-L3-04-01-014",
  "owner_module_id": "LAMYNUS-L2-04-01",
  "parent_capability_id": "cap.04-01.transform-command-smart-flow-pull-down-curves",
  "milestone_id": "M03",
  "target_milestone": "M08",
  "execution_stage": "E13",
  "title": "Transform · Smart Flow Pull Down Curves — menu binding — Triển khai service hoặc adapter đúng owner",
  "task_name": "Triển khai service hoặc adapter đúng owner",
  "tag": "febe",
  "implementation_role": "ui_command_adapter",
  "work_kind": "MENU_BINDING_ACCEPTANCE",
  "phase": 2,
  "status": "PLANNED_NOT_EXECUTED",
  "readiness": "BLOCKED_BY_G00_E12_G_MVP_AND_LOCAL_SOURCE",
  "source_repo": "https://github.com/QymIs-Tech/QymCAD",
  "source_revision_candidate": "c116f8f224ebffe0ada049c91c0d15df3634f00d",
  "source_paths_verified_locally": [],
  "reuse_decision": "PENDING_LOCAL_SOURCE_AUDIT",
  "estimated_scope": null,
  "origin_manual_refs": [
    {
      "manual_id": "book2",
      "filename": "matrix_8_manual_book2.pdf",
      "printed_page": 245,
      "pdf_page_1based": 19,
      "precision": "toc_exact",
      "provenance": "INHERITED_FROM_CANONICAL_L3; verify exact pages at execution before implementation"
    },
    {
      "manual_id": "book2",
      "filename": "matrix_8_manual_book2.pdf",
      "printed_pages": [
        235,
        266
      ],
      "pdf_pages_1based": [
        9,
        40
      ],
      "precision": "parent_l2_range",
      "provenance": "INHERITED_FROM_CANONICAL_L3; verify exact pages at execution before implementation"
    }
  ],
  "source_command_candidate_from_l3": "Smart Flow Pull Down Curves",
  "source_command_verification_status": "INHERITED_FROM_L3_UNCONFIRMED_IN_LOCAL_RUNTIME",
  "purpose": "Bind menu/commandline for documented Transform Tools command “Smart Flow Pull Down Curves”; reuse owning geometry service rather than reimplement its algorithm",
  "owner_rule": "The named command is a GUI/command-line action only. Call the designated implementation owner; do not create a second geometry kernel or duplicate data stores.",
  "expected_domain_inputs": "Selection context + typed command arguments for Transform · Smart Flow Pull Down Curves — menu binding; dispatch to owner LAMYNUS-L2-04-05 (feature 006), not a duplicate math engine.",
  "expected_behavior_oracle": "Invoke alias/menu/F6 with valid and invalid selection; assert it calls registered LAMYNUS-L2-04-05 service once and reports the result.",
  "high_risk_negative_case": "Unsupported selected type, missing implementation or ambiguous alias: disabled/error without success notification.",
  "inputs": [
    "specs/03-ms03-curve-surface-solid-3dm/13-febe-matrix-transform-toolbar-bridges/014-febe-transform-command-smart-flow-pull-down-curves/l3.json",
    "specs/03-ms03-curve-surface-solid-3dm/13-febe-matrix-transform-toolbar-bridges/module.json",
    "specs/00-contracts/MATRIX9_FIRST_CONTRACTS.md",
    "specs/00-contracts/MATRIX_WORKBENCH_UI.md",
    "planning/E13.md",
    "planning/GATES_AND_EVIDENCE.md",
    "planning/DEPENDENCY_AND_RELEASE_POLICY.md",
    "planning/M00/SOURCE_AUDIT_V012.md",
    "planning/M08/LUNA_START_HERE.md",
    "Local QymCAD checkout at verified SHA (not included; check actual source)",
    "Selection context + typed command arguments for Transform · Smart Flow Pull Down Curves — menu binding; dispatch to owner LAMYNUS-L2-04-05 (feature 006), not a duplicate math engine."
  ],
  "outputs": [
    "implementation/evidence/M08/LAMYNUS-L4-04-01-014-02/build-and-tests.json",
    "implementation/evidence/M08/LAMYNUS-L4-04-01-014-02/operation-review.md"
  ],
  "api_contract_and_callers": [
    "Canonical owner: LAMYNUS-L2-04-01; capability: cap.04-01.transform-command-smart-flow-pull-down-curves; role: ui_command_adapter.",
    "Dependent owner modules (check actual API after source audit): LAMYNUS-L2-01-11, LAMYNUS-L2-02-06, LAMYNUS-L2-03-07, LAMYNUS-L2-04-05, LAMYNUS-L2-04-08.",
    "Typed contract MUST include IDs/units/frames/tolerance/transaction/errors, and preview snapshot; specific Rust structs/functions not asserted until local inspection.",
    "Transform menu adapter routes to module owner, never instantiates a parallel OCCT algorithm."
  ],
  "steps": [
    "Use confirmed command registry and invoke owning LAMYNUS-L2-04-05 service; no local BRep or deform/morph implementation in toolbar/menu.",
    "Register only verified aliases, menu placement, selection enablement, parameter collection, cancelable command request and structured errors.",
    "Use 1 shared dispatch route for menu, command line and F6, without duplicating transactions or feature graph nodes.",
    "Write adapter tests for one dispatch call, correct typed arguments, rejected inputs, disabled/unavailable states and graceful errors; run real executable/UI checks.",
    "Record actual source diff/test command/review; deliver manual UI acceptance pending tester."
  ],
  "preconditions": [
    "G00 signed PASS + local license and OCCT-Rust FFI evidence",
    "E01–E12 signed PASS; M07 & previous MVP regression fixtures available",
    "G-MVP reviewer signed PASS; E13 must not compromise MVP baseline",
    "Local QymCAD checkout at verified repository SHA; actual Rust/OCCT toolchain, golden fixture thresholds recorded",
    "Every depends_on_task_ids task PASS with evidence; if not stop BLOCKED_DEPENDENCY"
  ],
  "depends_on_task_ids": [
    "LAMYNUS-L4-04-01-014-01",
    "LAMYNUS-L4-04-05-006-03"
  ],
  "depends_on_module_ids": [
    "LAMYNUS-L2-01-11",
    "LAMYNUS-L2-02-06",
    "LAMYNUS-L2-03-07",
    "LAMYNUS-L2-04-05",
    "LAMYNUS-L2-04-08"
  ],
  "geometry_invariants": [
    "Canonical shapes/curves via Rust domain + OCCT FFI; never treat renderer tessellation or viewport cache as authoritative BRep.",
    "Use documented source/target frames; mm model units; numeric and topology tolerances from approved G00, not guessed values.",
    "EntityId/FeatureId/LayerId/InstanceId & provenance stable; preserve non-selected entities, layer locks and instance semantics.",
    "Preview read-only against committed model; Cancel same document hash; one Commit equals one atomic Undo transaction; error rolls back.",
    "History dependency directed acyclic graph, serializable stable parameter schema, deterministic recompute, no silent source detach.",
    "MVP golden fixtures and existing M07 STL/cutters must not regress after E13.",
    "Menu/F6 command owns no geometry implementation; verified owner service is sole writer.",
    "Invoke alias/menu/F6 with valid and invalid selection; assert it calls registered LAMYNUS-L2-04-05 service once and reports the result."
  ],
  "error_cases": [
    "Empty/wrong type selection; document locked, missing asset/feature ID, stale reference.",
    "Zero/NaN/Inf/singular transforms, tolerance or invalid geometry.",
    "OCCT exception, FFI failure, OOM/resource limit, canceled transaction.",
    "Missing source/gate/evidence: BLOCKED, never fabricate implementation or source filenames.",
    "Unsupported selected type, missing implementation or ambiguous alias: disabled/error without success notification."
  ],
  "files_expected_to_touch": [
    "specs/03-ms03-curve-surface-solid-3dm/13-febe-matrix-transform-toolbar-bridges/014-febe-transform-command-smart-flow-pull-down-curves/l3.json (READ ONLY)",
    "specs/03-ms03-curve-surface-solid-3dm/13-febe-matrix-transform-toolbar-bridges/module.json (READ ONLY)",
    "REAL_SOURCE_FILES_MUST_BE_DISCOVERED_AND_LOGGED_IN_PHASE_01 (no invented crate paths)",
    "implementation/evidence/M08/LAMYNUS-L4-04-01-014-02/*",
    "tests/fixtures/m08/* (proposed only; create in actual implementation workspace after checkout)"
  ],
  "automated_tests": [
    "Invoke alias/menu/F6 with valid and invalid selection; assert it calls registered LAMYNUS-L2-04-05 service once and reports the result.",
    "Unsupported selected type, missing implementation or ambiguous alias: disabled/error without success notification.",
    "Contract mock verifies exactly one dispatch; unsupported command disabled, user receives actionable error.",
    "Selection, F6/menu/command-line parity and one transaction per command; Cancel leaves doc hash equal."
  ],
  "manual_steps_and_expected": [
    "With tested desktop build, select correct geometry for Transform · Smart Flow Pull Down Curves — menu binding; open the documented menu/command/builder (verify actual alias first). Expected: only valid contextual selection enables the action.",
    "Enter typed values corresponding to Selection context + typed command arguments for Transform · Smart Flow Pull Down Curves — menu binding; dispatch to owner LAMYNUS-L2-04-05 (feature 006), not a duplicate math engine.. Expected: immediately visible preview and clear constraints; raw source geometry remains unchanged before Commit.",
    "Check result: Invoke alias/menu/F6 with valid and invalid selection; assert it calls registered LAMYNUS-L2-04-05 service once and reports the result.. Record numerical/visual actual vs expected (do not use render alone to establish BRep correctness).",
    "Cancel and compare document state digest; repeat and Commit exactly once, Undo/Redo and Save/Open. Expected: history/IDs/materials/units retained.",
    "Try failure: Unsupported selected type, missing implementation or ambiguous alias: disabled/error without success notification.. Expected: explicit diagnostic and no partial side effects. Log tester, build SHA, GPU, OS, date, screenshot/video and sign-off."
  ],
  "fixture_ids": [
    "M08-FX-04-01-014",
    "M08-NEG-04-01-014",
    "M08-FX-HISTORY",
    "MVP-BASELINE-APPROVED"
  ],
  "pass_criteria": [
    "All declared dependency tasks and external G00/G-MVP gates have actual PASS/reviewer evidence before code is accepted.",
    "Actual source paths/sha, OCCT version, toolchain, commands/exit codes and typed API diff documented.",
    "Deterministic positive and failure tests satisfy the feature-specific oracle and error contract.",
    "Invoke alias/menu/F6 with valid and invalid selection; assert it calls registered LAMYNUS-L2-04-05 service once and reports the result.",
    "Unsupported selected type, missing implementation or ambiguous alias: disabled/error without success notification.",
    "No silent success, no document corruption, no history cycle, no broken MVP regression.",
    "FEBE requires independent tester evidence before task PASS; reviewer signs separately."
  ],
  "release_evidence": [
    "source_sha",
    "tested_sha",
    "timestamp_utc",
    "os_arch_gpu",
    "rust_toolchain",
    "occt_version_build_hash",
    "license_ownership_review",
    "commands_exit_codes_logs",
    "fixture_ids_units_tolerances",
    "expected_actual_numeric_diffs",
    "document_history_hash_before_after",
    "mvp_regression_baseline",
    "screenshot_video_paths_if_febe",
    "tester",
    "reviewer",
    "known_limitations"
  ],
  "failure_policy": "If G00/E12/G-MVP/source/legal/golden fixtures or upstream task PASS missing: BLOCKED. If data corruption, incorrect rigid gem geometry, UV flip/undetected distortion, failed atomic save/history regression: FAIL; never mark DONE from plans alone.",
  "task_relpath": "planning/M08/04-01-014/02-02-owner-operation-or-dispatch/l4.json",
  "mvp_regression_required": true,
  "cross_milestone_owner_retained": true
}
