# LAMYNUS Live menu latency on Windows

A local client replayed 28 steps on an isolated interactive Matrix window through the menu adapter and MCP Live. Timing starts after connection and ends after checking the final object list. It includes selection, prompt input and state reads. It excludes startup, chat latency, recording pauses and save. Only the six fixture guides were deleted. No geometry quality settings were reduced.

| Operation group, cumulative seconds | Previous Debug | Updated Debug | First updated Release |
|---|---:|---:|---:|
| Ring | 2.420 | 0.872 | 0.210 |
| Ring Rail ×2 | 1.582 | 0.645 | 0.119 |
| Gem Loader | 1.377 | 0.523 | 0.135 |
| Gem on Curve ×2 | 5.201 | 2.464 | 0.266 |
| Array Polar | 1.837 | 0.731 | 0.086 |
| Gem Cutter Library | 21.855 | 11.081 | 1.126 |
| Prong Adder | 4.487 | 1.526 | 0.153 |
| Circle | 2.855 | 1.106 | 0.072 |
| Interpolate ×3 | 17.430 | 8.392 | 0.504 |
| SubD Pipe ×4 | 15.301 | 10.370 | 0.218 |
| Delete ×5 | 15.237 | 10.935 | 0.133 |
| SubD Sphere | 5.074 | 3.739 | 0.070 |
| Mirror ×2 | 12.427 | 9.631 | 0.150 |
| Zoom Extents ×2 | 1.767 | 0.238 | 0.092 |
| Layer | 0.232 | 0.046 | 0.048 |
| **Full replay including checks** | **111.183** | **62.946** | **3.474** |
| Save separately | 80.589 | 78.952 | 0.066 |

Release repeats took 3.433 and 3.468 seconds. These are local samples. The Debug comparison includes client changes and a separately linked test executable during a concurrent build. The large end-to-end improvement also includes switching the local launchers to Release. No isolated kernel speedup is claimed for Mirror, Pipe or Save.

The live bridge blocks on accept and writes one serialized line per message. A guarded answer checks the prompt in the same UI turn. Only explicit unknown-tool rejection uses the legacy state check. The local replay reuses complete selection and command snapshots. The cutter panel borrows the session. Preserve reuses the staged difference mesh and updates disposition and summary. Debug Preserve fell from 9.333 to 0.290 seconds while Boolean itself took 8.961 and 9.135 seconds.

## Verification

All four updated runs matched 75 baseline object summaries including placements, layers and gem sizes. The model had 19 stones, 40 prongs, 11 pipes, four spheres and one shank with 18 applied cutters. Reopened baseline and first Release files matched across 21,086 oriented binary STL triangles grouped by object type, allowing triangle order and cyclic vertex rotation. This checks exported mesh coordinates at STL precision.

Nine adapter tests passed including legacy fallback through headless prompts, idle refusal and single delivery. Menu dispatch gave 362 accepted routes and 12 expected preconditions. Eight cutter and ten Builder integration tests passed using the compiled Debug libraries. The active desktop locked the Debug executable, so the cutter test and benchmark were linked separately in target/debug/deps. The library unit suite could not compile due to existing API drift including CanonicalBrep. Guarded idle input and active answers were checked on live windows instead.

The [library fixture follow-up](2026-12-13-canonical-brep-library.md) resolved the compiler blocker and records remaining execution failures. Next, profile larger meshes and more cutter counts independently.
