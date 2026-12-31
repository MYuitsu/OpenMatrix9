{
  "schema_version": "lamynus.m07.l4.v1",
  "task_id": "LAMYNUS-L4-04-18-006-02",
  "parent_l3_id": "LAMYNUS-L3-04-18-006",
  "owner_module_id": "LAMYNUS-L2-04-18",
  "parent_capability_id": "cap.04-18.cutters-geometry-watertight-check",
  "milestone_id": "M07",
  "target_milestone": "M07",
  "execution_stage": "E12",
  "task_name": "Nối dịch vụ/thuật toán owner hiện hữu và geometry safety",
  "title": "Cutters Geometry Watertight Check — Nối dịch vụ/thuật toán owner hiện hữu và geometry safety",
  "tag": "febe",
  "work_kind": "OWNER_INTEGRATION",
  "phase": 2,
  "status": "PLANNED_NOT_EXECUTED",
  "readiness": "BLOCKED_BY_G00_E11_AND_LOCAL_SOURCE",
  "source_repo": "https://github.com/QymIs-Tech/QymCAD",
  "source_revision_candidate": "746a17f127897e921a57118b6caad08968602bf5",
  "source_paths_verified_locally": [],
  "reuse_decision": "PENDING_LOCAL_SOURCE_AUDIT",
  "estimated_scope": null,
  "origin_manual_refs": [
    {
      "manual_id": "book2",
      "filename": "matrix_8_manual_book2.pdf",
      "printed_pages": [
        498,
        518
      ],
      "pdf_pages_1based": [
        272,
        292
      ],
      "precision": "verified_pdf_text_in_current_session"
    }
  ],
  "purpose": "Query canonical OCCT BRep health, orientation, self-intersections, naked/nonmanifold edges as supported; output reproducible findings with geometric references and reproduction fixtures.",
  "inputs": [
    "Canonical L3: specs/07-ms07-cutters-manufacturing-check/03-febe-ring-finger-plane-quad-cutters/006-febe-cutters-geometry-watertight-check/l3.json",
    "Owner module: specs/07-ms07-cutters-manufacturing-check/03-febe-ring-finger-plane-quad-cutters/module.json",
    "specs/00-contracts/MATRIX9_FIRST_CONTRACTS.md",
    "specs/00-contracts/MATRIX_WORKBENCH_UI.md",
    "planning/E12.md",
    "planning/GATES_AND_EVIDENCE.md",
    "planning/DEPENDENCY_AND_RELEASE_POLICY.md",
    "planning/M00/SOURCE_AUDIT_V012.md",
    "QymCAD checkout at pinned source SHA; local exists only if verified during execution",
    "Target EntityId(s), BRep validity, open edge classification, wall/bounding measures and mesh when available, units + tolerances."
  ],
  "expected_domain_inputs": "Target EntityId(s), BRep validity, open edge classification, wall/bounding measures and mesh when available, units + tolerances.",
  "outputs": [
    "implementation/evidence/M07/LAMYNUS-L4-04-18-006-02/geometry-or-service-tests.json",
    "implementation/evidence/M07/LAMYNUS-L4-04-18-006-02/source-diff-review.md"
  ],
  "api_contract_and_callers": [
    "Caller capability: cap.04-18.cutters-geometry-watertight-check; owner LAMYNUS-L2-04-18.",
    "Related modules: LAMYNUS-L2-04-02, LAMYNUS-L2-01-10.",
    "Final source-level function names must be pinned from local checkout before code; candidates are NOT claims.",
    "Canonical geometry owner is LAMYNUS-L2-01-10; F6/menu/builder must call shared service not implement BRep/Boolean themselves."
  ],
  "steps": [
    "Đọc contract PASS của phase 01, kiểm code owner khác có thật ở pinned working copy.",
    "Viết thay đổi tối thiểu ở owner đã kiểm chứng; UI module chỉ điều phối, không copy OCCT Booleans, meshing, persistence hoặc history.",
    "Dùng typed inputs; implement validation/explicit error/preview isolation/rollback; ghi retry policy, timeout/cancellation như source thật hỗ trợ.",
    "Thêm test fixture tự tạo và assertions về hình học, units, IDs, transaction state; dùng tolerance/threshold từ G00.",
    "Chạy formatter, linter, unit/integration tests target, regressions E07/E09–E11 liên quan; ghi exact command/exit/log."
  ],
  "preconditions": [
    "G00-01 .. G00-07 PASS + reviewer/license sign-off",
    "E01..E11 PASS with evidence; E11 source contracts available",
    "Local QymCAD checkout, pinned SHA verified; OCCT/FFI build/golden fixtures reproducible",
    "M07 source/legal and numeric tolerances approved before implementation"
  ],
  "depends_on_task_ids": [
    "LAMYNUS-L4-04-18-004-02",
    "LAMYNUS-L4-04-18-006-01"
  ],
  "depends_on_module_ids": [
    "LAMYNUS-L2-04-02",
    "LAMYNUS-L2-01-10"
  ],
  "geometry_invariants": [
    "BRep truth stays in OCCT, never GPU/render mesh.",
    "Document EntityId/FeatureId/LayerId/InstanceId stability, world units mm at manufacturing export.",
    "No unapproved geometry tweak (move/scale) to force Boolean; warn and block instead.",
    "Preview/cancel cannot mutate canonical document. One commit = one undoable transaction.",
    "Unexpected naked edges/non-manifold/crossing surfaces fail pre-export validation.",
    "Closed valid ring; intentionally split open; cracks; inverted orientation; shell gap; disconnected solids; post-Boolean failure; export prohibited until PASS."
  ],
  "error_cases": [
    "No geometry / empty selection",
    "Invalid or degenerate BRep",
    "Unsupported/unknown unit or tolerance",
    "Ambiguous/stale EntityId",
    "Locked/hidden/wrong-type target",
    "OCCT/FFI failure, cancellation, output write failure",
    "Missing validated source or dependency: BLOCKED, not silent stub"
  ],
  "files_expected_to_touch": [
    "specs/07-ms07-cutters-manufacturing-check/03-febe-ring-finger-plane-quad-cutters/module.json (READ ONLY for ownership/contract check)",
    "specs/07-ms07-cutters-manufacturing-check/03-febe-ring-finger-plane-quad-cutters/006-febe-cutters-geometry-watertight-check/l3.json (READ ONLY; canonical requirement)",
    "VERIFIED_SOURCE_PATHS_TO_BE_FILLED_AFTER_LOCAL_AUDIT (no invented crate/file paths)",
    "implementation/evidence/M07/LAMYNUS-L4-04-18-006-02/*",
    "tests/fixtures/m07/* (self-authored; proposed destination, create only after repo layout audit)"
  ],
  "automated_tests": [
    "Closed valid ring; intentionally split open; cracks; inverted orientation; shell gap; disconnected solids; post-Boolean failure; export prohibited until PASS.",
    "Invalid input & OCCT failure: assert before/after document hash equality and no resource leak.",
    "Expected numerical tolerances must come from signed G00 fixtures, not invented constants."
  ],
  "manual_steps_and_expected": [
    "Open real Windows Lamynus build at tested SHA; invoke Cutter Manufacturing Geometry Check through Cutters or registered contextual F6 entry. Expected: enabled only for valid typed selection.",
    "Apply valid parameters (Target EntityId(s), BRep validity, open edge classification, wall/bounding measures and mesh when available, units + tolerances.) and move controls. Expected: preview changes deterministically; geometry uncommitted and inputs visible.",
    "Click Cancel: expected identical document IDs, feature DAG, visibility and body count; repeat then Commit: exactly one undoable transaction.",
    "Perform Undo/Redo then Save/Open; expected stable IDs, geometry and controls, no silent detach or success toast on errors.",
    "Exercise failure case (Closed valid ring; intentionally split open; cracks; inverted orientation; shell gap; disconnected solids; post-Boolean failure; export prohibited until PASS.); expected actionable warning and no partial write. Record tester/date/OS/GPU/screenshots/video/actual results."
  ],
  "fixture_ids": [
    "M07-FX-04-18-006",
    "M07-NEG-04-18-006",
    "M07-FX-ROLLBACK"
  ],
  "pass_criteria": [
    "Evidence outputs exist, include exact commands + exit codes and expected/actual assertions.",
    "No silent no-op, no geometrical success by renderer only, and no rollback/Undo/Redo regressions.",
    "Upstream source checked locally, pin SHA and actual touched files recorded, dependencies PASS.",
    "Closed valid ring; intentionally split open; cracks; inverted orientation; shell gap; disconnected solids; post-Boolean failure; export prohibited until PASS.",
    "For FEBE: manual execution and independent human acceptance required before DONE."
  ],
  "release_evidence": [
    "source_sha",
    "tested_sha",
    "timestamp_utc",
    "os_arch_gpu",
    "rust_toolchain",
    "occt_version_build_hash",
    "commands_exit_codes_logs",
    "fixture_ids_units_tolerances",
    "expected_actual_numeric_diffs",
    "screenshot_video_paths_if_febe",
    "tester",
    "reviewer",
    "known_limitations",
    "regression_result"
  ],
  "failure_policy": "BLOCKED if G00/E11/source/fixture absent; FAIL on invalid geometry, wrong units, corruption, lost references or silent success; never mark DONE without evidence.",
  "task_relpath": "planning/M07/04-18-006/02-02-domain-integration/l4.json",
  "manual_command_verified_in_pdf": null,
  "manual_command_verification_status": "MANUAL_UI_LABEL_ONLY_NOT_AN_EXECUTABLE_ALIAS"
}
