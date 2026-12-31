# Gem Cutter Library menu validation

LAMYNUS-L3-04-16-003 remains partial. With Matrix 0.9.5 enabled, selecting one mesh band and 18 native gems previously left the unchanged band and 18 separate cutters despite Boolean=On. The dispatcher now uses the host cutter for a single mesh body and host-readable gems when the command owner is lamynus_matrix or lamynus_cutters. SDK gem records the host cannot interpret fall back to the existing handler.

## Reproduction

1. Enable the standard Matrix menu. Make a SubD ring, one unselected center gem and 18 round side gems using Gem on Curve. Remove the construction rails. Confirm 20 objects.
2. Select the band and the side gems. Invoke BuilderGemCutterLibrary from the menu. Set ScaleX=101, ScaleY=142, ZScale=130, ZOffset=0.06, Boolean=On, Preserve=Remove and confirm.
3. Check that the mesh changes, all gems remain and the document still has 20 objects. Undo and Redo should restore the respective object lists. Repeat with GemCutterLibrary and gvGemCutterLibrary.

## Evidence

The application test suite gem_cutters passed 8 of 8 tests. The Release MCP trial also checked both aliases and history. Local logs under build/logs are cargo-20261213-101222-621640-28744.log for tests, cargo-20261213-101432-001443-38012.log for Release and menu-DDLR-651/trial.log for the interactive trial.

The scaled Setting Azure seat approximates a U-cut. Verify cross sections before manufacturing. A separate Boolean Builder operation with 18 standalone cutters reached its CSG work limit. This change leaves that limit in place.

## SubD Ring input precision

The first recorded run revealed a discrepancy between the headless command and its desktop preview. The desktop accepted 16.92 mm, then the idle quick slider snapped the diameter to 17 mm at the next frame. The exported band measured 17 mm. The slider now applies its step only to edits. The value field shows extra precision when required.

The regression subd_ring_diameter_survives_idle_builder_frames enters the size, renders idle frames and changes the profile. All 10 Builder and 8 Gem Cutter tests passed sequentially with a 32 MiB test stack. See build/logs/cargo-20261213-104313-953065-45268.log and the Debug build log cargo-20261213-104117-804714-25444.log.

The corrected desktop recording used an empty document, the standard Matrix menu and MCP Live. Reopening without add-ons preserved all 75 object records. Independent mesh measurements gave 16.92 mm along both bore axes, a 3.05 by 1.85 mm base and a 7.20 mm table height above the inner crown. The 18 shoulder stones showed no surface crossings with each other or the cut band. All 40 small prongs intersected the band. The four main tip centers measured (±2.35, ±2.35, 14.54) mm. These are reconstruction choices. The checks do not establish casting readiness. Local logs are menu-DDLR-651/check-en.log and menu-DDLR-651/measured.log under build/logs.
