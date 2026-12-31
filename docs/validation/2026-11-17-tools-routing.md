# Tools icon routing snapshot — 2026-11-17

The headless controller fixture resolves all 31 icons for each installed package and again after disabling it. This is routing evidence, not proof of the command behavior, desktop interaction, native DLL, or milestone completion. The package is built and installed by the host fixture; its commands run in-process over the add-on JSON boundary. The standalone Tools package does not contain Boolean Builder. The 124 observations are in [the JSON snapshot](2026-11-17-tools-route-snapshot.json).

Join History remains visible and disabled, including the F6 availability decision; typed aliases and direct add-on starts refuse without changing document or Undo. Profile has a disabled fallback because the shared feature ID implements Profile Placer. Its add-on route is unaffected. The owner and outstanding semantics for each icon remain in [the gap plan](../plans/2026-11-16-tools-menu-gap-plan.md).

| Icon | Matrix installed | Tools installed | Package disabled fallback |
| --- | --- | --- | --- |
| `BuilderRingRail` | `BuilderRingRail` (enabled) | `BuilderRingRail` (enabled) | `LAMYNUS-TOOLS-001` (disabled) |
| `BuilderProfilePlacer` | `BuilderProfilePlacer` (enabled) | `BuilderProfilePlacer` (enabled) | `LAMYNUS-TOOLS-002` (enabled) |
| `BuilderOutsideRingRail` | `BuilderOutsideRingRail` (enabled) | `BuilderOutsideRingRail` (enabled) | `LAMYNUS-TOOLS-003` (enabled) |
| `BuilderCustomRail` | `BuilderCustomRail` (enabled) | `BuilderCustomRail` (enabled) | `LAMYNUS-TOOLS-004` (enabled) |
| `BuilderFourProfile` | `BuilderFourProfile` (enabled) | `BuilderFourProfile` (enabled) | `LAMYNUS-TOOLS-032` (enabled) |
| `BuilderMetalWeights` | `BuilderMetalWeights` (enabled) | `BuilderMetalWeights` (enabled) | `LAMYNUS-TOOLS-006` (enabled) |
| `BuilderResize` | `BuilderResize` (enabled) | `BuilderResize` (enabled) | `LAMYNUS-TOOLS-007` (disabled) |
| `BuilderSurfacePullback` | `BuilderSurfacePullback` (enabled) | `BuilderSurfacePullback` (enabled) | `LAMYNUS-TOOLS-008` (disabled) |
| `BuilderBermarkLibrary` | `BuilderBermarkLibrary` (enabled) | `BuilderBermarkLibrary` (enabled) | `LAMYNUS-TOOLS-009` (disabled) |
| `BuilderStullerFindingsLibrary` | `BuilderStullerFindingsLibrary` (enabled) | `BuilderStullerFindingsLibrary` (enabled) | `LAMYNUS-TOOLS-010` (disabled) |
| `gvSmartTarget` | `gvSmartTarget` (enabled) | `gvSmartTarget` (enabled) | `LAMYNUS-TOOLS-011` (disabled) |
| `gvSmartTargetAdd` | `gvSmartTargetAdd` (enabled) | `gvSmartTargetAdd` (enabled) | `LAMYNUS-TOOLS-013` (disabled) |
| `gvSmartTargetOnCrvEnd` | `gvSmartTargetOnCrvEnd` (enabled) | `gvSmartTargetOnCrvEnd` (enabled) | `LAMYNUS-TOOLS-011` (disabled) |
| `gvSmartBlend` | `gvSmartBlend` (enabled) | `gvSmartBlend` (enabled) | `LAMYNUS-TOOLS-012` (disabled) |
| `gvSmartMSR` | `gvSmartMSR` (enabled) | `gvSmartMSR` (enabled) | `LAMYNUS-TOOLS-015` (disabled) |
| `gvJoinHistory` | `gvJoinHistory` (disabled) | `gvJoinHistory` (disabled) | `LAMYNUS-TOOLS-017` (disabled) |
| `BuilderImageTrace` | `BuilderImageTrace` (enabled) | `BuilderImageTrace` (enabled) | `LAMYNUS-TOOLS-016` (disabled) |
| `BuilderObjectChecker` | `BuilderObjectChecker` (enabled) | `BuilderObjectChecker` (enabled) | `LAMYNUS-TOOLS-018` (disabled) |
| `BuilderMeshRepair` | `BuilderMeshRepair` (enabled) | `BuilderMeshRepair` (enabled) | `LAMYNUS-TOOLS-020` (disabled) |
| `Builder3dPrinting` | `Builder3dPrinting` (enabled) | `Builder3dPrinting` (enabled) | `LAMYNUS-TOOLS-019` (disabled) |
| `BuilderProfile` | `BuilderProfile` (enabled) | `BuilderProfile` (enabled) | `LAMYNUS-TOOLS-002` (disabled) |
| `BuilderProfileMerge` | `BuilderProfileMerge` (enabled) | `BuilderProfileMerge` (enabled) | `LAMYNUS-TOOLS-034` (enabled) |
| `BuilderProfileEndCap` | `BuilderProfileEndCap` (enabled) | `BuilderProfileEndCap` (enabled) | `LAMYNUS-TOOLS-033` (enabled) |
| `BuilderCustomRailAdvanced` | `BuilderCustomRailAdvanced` (enabled) | `BuilderCustomRailAdvanced` (enabled) | `LAMYNUS-TOOLS-035` (enabled) |
| `BuilderObjectOnCrv` | `BuilderObjectOnCrv` (enabled) | `BuilderObjectOnCrv` (enabled) | none |
| `BuilderSurfaceInset` | `BuilderSurfaceInset` (enabled) | `BuilderSurfaceInset` (enabled) | `LAMYNUS-TOOLS-038` (disabled) |
| `BuilderMeshReducer` | `BuilderMeshReducer` (enabled) | `BuilderMeshReducer` (enabled) | `LAMYNUS-TOOLS-037` (disabled) |
| `BuilderMesh` | `BuilderMesh` (enabled) | `BuilderMesh` (enabled) | `LAMYNUS-TOOLS-020` (disabled) |
| `BuilderCurveTransformTool` | `BuilderCurveTransformTool` (enabled) | `BuilderCurveTransformTool` (enabled) | `LAMYNUS-TOOLS-040` (disabled) |
| `BuilderCenterLine` | `BuilderCenterLine` (enabled) | `BuilderCenterLine` (enabled) | `LAMYNUS-TOOLS-042` (disabled) |
| `BuilderBooleanBuilder` | `BuilderBooleanBuilder` (enabled) | `LAMYNUS-TOOLS-041` (disabled) | `LAMYNUS-TOOLS-041` (disabled) |

Default addon_session: 18 passed, 2 ignored; no-default addon_session: 16 passed, 1 ignored. Builds use `L:/lamynus-target` and `-j 2`. The snapshot establishes icon target decisions only; remaining aliases, exact command semantics, disabled-package fallback equivalence, actual OS input, and owners marked unresolved in the plan require further work.
