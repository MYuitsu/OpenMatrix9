# Wada color themes · Windows · 2027-01-01

## Design

The three-color combinations of Sanzo Wada informed the hue choices. The screen colors below are Lamynus adaptations. Chroma and luminance were adjusted for a dark workspace, with a tinted prompt row and softer text instead of large fields of bright color.

| Theme and reference | Workspace | Menu | Command history | Ink | Prompt ink |
| --- | --- | --- | --- | --- | --- |
| [Indigo I-139](https://www.haishokusokan.com/palettes/139) | #303946 | #212D3F | #182334 | #BFCBD6 | #A9C6E5 |
| [Jade I-202](https://www.haishokusokan.com/palettes/202) | #303D40 | #203534 | #182928 | #C1D2CB | #A1D8BD |
| [Amber I-192](https://www.haishokusokan.com/palettes/192) | #393941 | #352D2D | #252127 | #D6CCC0 | #EDC48E |

Options → Colors & fonts previews the theme, including the shell, viewport and 16 adjustable regions. Selecting a theme keeps the current fonts. A saved profile includes the theme and all overrides. The reset action restores the original Lamynus colors. The [default workspace](2027-01-01-viewport-background.md) starts with near-black viewports (#020202), green docks and a green Command area. Manually selecting Indigo, Jade or Amber still applies the entire selected theme.

## Checks

The tests calculate relative luminance from linear RGB and compare the lighter value plus 0.05 to the darker value plus 0.05. The checks cover all three themes, 16 regions per theme and the 14 text-bearing areas. Minimum ratios in the tests are 7 for main ink on workspace, 6 for text-bearing base pairs and 4.5 for the simulated 16% hover mix. They do not measure physical glare, icon pixels or the effects of monitor calibration.

- Build passed with two jobs in the checkout target. See `build/logs/cargo-20270101-090202-946507-13064.log`.
- Ten focused Rust tests passed with a 16 MiB test stack. The scope included theme contrast, profile serialization, font retention, absent and legacy options files, preview cancellation, command entry and Ring Rail. See `build/logs/cargo-20270101-090317-983703-18596.log`.
- In an isolated Windows desktop run, a fresh configuration started in Indigo. Live MCP reported 602 objects at revision 90 on the private copy, including 533 meshes, 53 curves, nine surfaces and seven BReps. Zoom Extents and Shaded succeeded.
- Used the Info & Settings gear and Colors & fonts to switch to Jade and then Amber, confirming each with OK. Visually compared the full four-view layout for all three themes. The final isolated options file contained the Amber scheme, 16 region settings and the matching viewport RGB. The original model hash was unchanged. No private models or screenshots were added to this checkout.
- Remaining checks include a narrow display, detached tools and calibrated monitors. No native code or geometry changed.
