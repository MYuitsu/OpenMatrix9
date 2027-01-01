# Lamynus appearance profiles · Windows · 2027-01-01

## Scope

Options → Colors & fonts opens Appearance. The 16 targets cover Menu bar, Command history, Command input, Menu tabs, Main menu, Shortcuts, Icon history, Display, Snaps, Info & Settings, Layers, Projects, Builders & tools, Left dock, Right dock and Status bar. Dock backgrounds expose color only. The other targets support a font and text color. The default leaves existing theme roles in place. Active selections, object swatches and warning indicators retain semantic colors.

Each named profile snapshots the regional overrides and viewport background. Profiles are independent of dock layout, document and undo history. Save profile, Update profile and Delete edit the Options draft. OK writes options.json. Cancel discards the draft. The limit is 24 names of up to 48 characters and a 64 KiB options file. Existing preferences without an appearance key load with empty overrides. Installed fonts are loaded locally and named Windows options depend on font availability.

## Evidence

- Windows debug build completed in the repository target with two jobs. See `build/logs/cargo-20270101-083117-500161-13808.log`.
- The first unit run reached seven passes and then exhausted the default test thread stack in the existing Options click test. With `RUST_MIN_STACK=16777216`, nine tests passed in `build/logs/cargo-20270101-083215-654274-36188.log`. These cover named profile switching and bounds, legacy loading, preview cancellation and reload, viewport background, Ring Rail, typed and wrapped prompts, and Options entry points.
- Started an isolated Windows desktop session with a private model copy and a 16-region fixture. Live MCP reported 602 objects at revision 90 across 12 layers, including 533 meshes, 53 curves, 9 surfaces and 7 BReps. Shaded and Zoom Extents succeeded.
- Through Info & Settings → Options → Colors & fonts, selected Midnight, Ice and Verdana for Menu bar. Entered Halo Midnight, clicked Save profile and OK. Verified the saved map contained 16 regions matching the active map. Menu used #141C2C and #A5D6FF. Input retained #274558 and Semibold. History retained #191E28 and Mono. Viewport retained #303944.
- Restarted the test process, inspected all four views, menu, Command and sidebar. Confirmed the same model counts and unchanged options file hash. The original model hash was unchanged. Model files and screenshots remain outside the repository.

## Remaining coverage

The run used Windows fonts and the standard left dock. Follow up with a narrow display, a populated right dock, detached tool windows and platforms without the optional fonts. No new native interface or geometry operation was introduced.
