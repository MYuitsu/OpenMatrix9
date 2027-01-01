# Five sidebar regions and category targets · Windows

## Scope

In Indigo, Jade and Amber, Display has a steel blue background, Snaps uses green, Info & Settings uses plum, Main Menu uses a dark slate or charcoal tone, and the two shortcut rows including F6 use ochre. The F6 tool takes its colors from Shortcuts. Each theme supplies five distinct background and ink pairs. Header, tile and border colors follow that pair. Selecting a theme again applies the new colors to an existing configuration while retaining fonts. Saved profile snapshots are left intact.

The vertical category list now reserves 22 logical pixels for each click target and 2 between rows. Below 800 logical pixels of window height each row is 20 pixels high. The width follows 27% of available space, clamped to 74–94 logical pixels. The original 12 labels, groups, 20 commands per page, 5 × 4 compact layout, Classic layout and shortcut order are retained. The sidebar scrolls to reach lower panels when space is limited.

## Panel backgrounds

| Theme | Display | Snaps | Info & Settings | Main Menu | Shortcuts and F6 |
| --- | --- | --- | --- | --- | --- |
| Indigo | #1D3851 | #153E3D | #392946 | #222B40 | #473324 |
| Jade | #213C50 | #174135 | #3A3044 | #203131 | #473820 |
| Amber | #2D394E | #253E37 | #452B3D | #322B29 | #4B311C |

## Verification

- The Windows debug build passed in the existing target with two jobs. See `build/logs/cargo-20270101-095957-172208-12456.log`.
- All 14 selected Rust tests passed with a 16 MiB test stack. See `build/logs/cargo-20270101-100059-100092-35072.log`. The category test clicked 2 logical pixels inside alternating corners of each of the 12 targets at both 1280 × 720 and 1280 × 1000. The theme test checks distinct backgrounds, headers, tiles and edges within each of the three presets and a minimum header contrast ratio of 6. Tests also checked the slot counts at four dock widths, the two shortcut rows and creating and undoing Ring Rail from the sidebar.
- In a Windows session with a separate configuration and a private model copy, live MCP reported 602 objects. Shaded and Zoom Extents succeeded. Inspected the five colors under Indigo and clicked the lower-right edge of Cutters. The category changed correctly. The F6 button opened the amber floating panel. The original model hash was unchanged. Screenshots and models are outside source control.
- Jade and Amber were covered by palette tests. This desktop run only covered Indigo at the default dock width. Narrow display scaling and right-dock placement remain follow-ups.

## Preview 17 integration checks

The first combined run found three stale assumptions. A 260 px budget for the entire palette was smaller than the new category column alone. The color test ignored fills taller than 220 px. The full-history test required F6 to fit without scrolling even below 600 logical pixels. The tests now check the row pitch and shortcut gaps, sample the topmost full-width background, and exercise wheel scrolling where the viewport is too short. Application code and icon assets are unchanged from the tagged build.

All 47 chrome and 21 docking tests passed on Windows in `cargo-20270101-105529-640639-49060.log`. At 720 × 480 and 1366 × 768 with 150% scaling, the wheel brought the last shortcut and F6 into view even with a full history. At 600 logical pixels and above the tested compact layouts showed all twelve categories, twenty commands and both shortcut rows without scrolling. These measurements use simulated input and display scaling.
