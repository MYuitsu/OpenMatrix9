# Two-column menu and sidebar sizing

The compact Lamynus menu keeps its twelve category IDs and groups the buttons in six pairs. The 5 × 4 command grid, page numbers, shortcut order and F6 entry point are unchanged. Classic retains its horizontal category tabs and 10 × 2 command grid.

| Left button | Right button |
| --- | --- |
| Builder | Gems |
| Setting | Cutters |
| Curve | Surface |
| Solid | SubD |
| Transform | Art |
| Tools | Render |

Each button is 26 logical pixels high. Three pixels separate the rows and columns. The six rows occupy 171 pixels, down from 286 at a window height of 1,000. Lamynus measures each translated label in the chosen font. If it fits, it stays intact. Otherwise it uses a short form such as Trans or Surf. The tooltip shows the full localized name.

The compact menu caps command icons at 36 pixels and shortcut icons at 29. Snaps and Info & Settings use up to 13% larger icons with the final icon limited by the right edge. They retain the gaps between groups, both rows and the numeric snap increments. Display is unchanged.

## Windows checks

The Windows debug build in `cargo-20270101-112540-785473-23304.log` rendered all three widths at 1600 × 1000 with an isolated configuration. Each run reported 84 icons within the sidebar and no docking diagnostics. The last column measures the top of the Layers header from the top of the window.

| Sidebar width | Previous two-column draft | Final Layers position |
| ---: | ---: | ---: |
| 240 | 498.3 | 483.4 |
| 300 | 525.3 | 513.6 |
| 460 | 541.6 | 535.5 |

In the default 300 px dock the one-column preview had Layers at 628.3 px. The new menu frees 114.7 px for Layers and Projects.

Ten focused Rust tests passed in `cargo-20270101-112641-949360-18856.log`. Coverage includes English and Vietnamese labels at four text widths, clicks at alternating corners of every category, disjoint rows, fixed slot counts and right-edge placement. The desktop screenshots used English. Other installed fonts and operating systems can have different text metrics.

After changing the default viewport to Pine, the application passed 15 unit tests in `cargo-20270101-113212-847036-41196.log` and all 47 chrome and 21 docking tests in `cargo-20270101-113332-173432-45324.log`. At 1280 × 720 the three tested widths gave 43, 56 and 74 px category buttons. All 12 categories, 20 commands, 11 shortcuts and F6 were visible at each width, as well as at 1366 × 768 with 150% scaling and a 300 px dock.
