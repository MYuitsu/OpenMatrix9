# Gems: inventory of UI code — 2026-11-28

Scope: the 35 entries in the Gems section of `docs/matrix9-commands.md`.
This is a static source inventory, not an acceptance test. A registered panel
and render branch establish that UI code exists; they do not establish that a
command opens successfully for every input, matches Matrix9, or is complete.

| Menu positions | Commands | UI owner |
|---|---|---|
| 1, 12–14, 35 | Gem Loader; Custom Gem; Emerald; Baguette; Gem Positioner | `ToolPanel::Gem`, `gem_panel_ui` |
| 2–8, 11, 26, 31–32 | Gem on Curve; Advanced; Count; List; Multi; Profile; Guides; Gem on Surface; Follow; Flow; Splop | `ToolPanel::Placement`, `gem_placement_panel_ui` |
| 9–10, 15–18 | Orient to Gem; Halo; Baguette Channel; Tapered Baguette Between Two Curves; Gems Between Two Curves; Cluster | `ToolPanel::Cluster`, `gem_cluster_panel_ui` |
| 21–25, 33 | Auto Pavé; Manual Pavé; Pavé Azure; Pavé Prong; Gem Springs; Pavé Sphere | `ToolPanel::Pave`, `gem_pave_panel_ui` |
| 19–20, 27–30, 34 | Gem Reporter; Gem Map; Gem Control; Match Attributes; Save Style; Load Style; Gem Update | named `Gem*` panels, `gem_edits_panel_ui` |

Result for this definition: **35 of 35 have UI code, 0 of 35 have no UI
code**. Save Style and Load Style share a panel but have distinct session
branches. `ToolPanel::ALL` lists the panel identities; `sync_tools` maps active
sessions to them and `tool_body` dispatches their render bodies. Inspect
`session/gem*.rs` for the command-to-tool mappings and `ui/gem*.rs` for the
controls. Position 1 has aliases mapped to `GemTool::Loader`.

This count does not include additional actions outside the 35 menu entries,
such as Gem Links, History and Pavé Refresh. It does not count UI completeness,
Matrix parity, or passed desktop tests. Examples of known open work include
Object Browser desktop import, complete Matrix style geometry mapping for
converted `.mss`, and viewport and source cases. The combined desktop recording
was produced later; dock dragging is not being retested at the user's request.
Current scoped evidence and limits are in
`command-source-viewport-checklist.md`, `2026-11-22-gem-placement.md`,
`2026-11-27-matrix-style-archive.md`, and
`2026-11-28-gem-command-batch.md`.
