# Maximized Perspective orbit on a pavé ring · 2026-12-30

## Fixture and method

This test opens the existing local `Oval-Pave.lamx` study. The source has 56 meshes including one oval center stone, 14 round side stones, 36 prongs, a band, two gallery rails and two pipes. Its SHA-256 is `cf70880708f105246ba70908ee1041196ce52190ec2f7e01da4b226fa5d3d605`. The jewelry model and screenshots stay in the ignored build tree. Tests open the archive in place without saving it.

The first replay with the previous executable stalled during startup before any camera input. The baseline below adds a repaint request during the diagnostic UI pass and an orbit-only path to the existing native-window navigation replay. Both builds use the same renderer settings, scene, framing, scripted right-button input and automatic cadence. The tests maximize Perspective, fit the model and move the eye closer by dividing target distance by the zoom factor. The test takes a screenshot with the button down, then releases at the same cursor location and waits for a settled image. The final harness adds four stationary pointer ticks before capture so the prior submission can publish. Screenshot encoding is synchronous and not representative of interactive work.

The default Light run uses a 1600 × 1000 native window. The CAD pane expands to 1300 × 888. Motion captures are taken using the real GPU window on the local RTX 3060. No physical mouse, screen scan-out or high-DPI monitor latency was measured.

## Reproduction

Use an empty interaction log path on each run and leave `LAMYNUS_FRAME_HZ` unset. Replace the paths with local absolute paths when using another checkout. The example shows the final Shaded run. For the close pass use zoom 2.1 and 454 steps. For Wireframe and Plastic substitute the corresponding command. No audit variables are needed in normal use.

```powershell
$env:LAMYNUS_NAVIGATION_AUDIT = "364"
$env:LAMYNUS_NAVIGATION_AUDIT_VIEWS = "1"
$env:LAMYNUS_NAVIGATION_AUDIT_ORBIT = "Shaded"
$env:LAMYNUS_NAVIGATION_AUDIT_ZOOM = "1.22"
$env:LAMYNUS_INTERACTION_LOG = "L:/Lamynus/build/logs/pave-example.jsonl"
$env:LAMYNUS_NAVIGATION_AUDIT_MOVING_SCREENSHOT = "L:/Lamynus/build/logs/pave-example-moving.png"
$env:LAMYNUS_NAVIGATION_AUDIT_SCREENSHOT = "L:/Lamynus/build/logs/pave-example.png"
rtk proxy target/release/lamynus.exe --ui build/logs/ring-mcp-1213-0744/Oval-Pave.lamx
```

For each run, count distinct published Perspective frame IDs over the dragging interval, excluding the initial 500 ms and final 250 ms. Divide this count by the full remaining time. Compute publication gaps from successive timestamps in that window. GPU times come from the viewport timer, excluding application presentation and VSync. Inspect `viewport_counters` for moving target size, sample count, preparation counts and target rebuilds. Compare the final held and released RGB frames in the viewport at identical camera coordinates.

## What changed

The first Shaded image showed a triangulation pattern on the band and prongs. Every polygon carried a separate normal and interior wires crossed the display surface. For ordinary indexed meshes without authored normals, the presentation worker now shares angle-weighted display normals along consistently oriented two-face edges whose normals differ by at most 35°. It preserves boundaries, sharp edges, disconnected vertex indices and non-manifold edges. Recognized gems, CAD face groups, sculpt and cages keep their separate paths. Shaded omits those smooth interior lines on unselected mesh objects. Wireframe retains the polygon wires. Geometry, face indices used by picking, dimensions and archive content stay unchanged.

The GPU resolves MSAA into the final texture only on the last nonempty pass. Grid, face, selection and transform overlays still draw in order. Point and polygon flags are computed once per presentation snapshot. An empty selection avoids scanning scene objects for a transform during orbit.


At 60 Hz the application can now accept a native redraw callback up to 3 ms before the scheduled time (previously 1 ms). The replay uses the same allowance. Each rendered frame still advances the clock by a full period. At 24 and 30 Hz the allowance stays at 1 ms. VSync stays enabled. Trial runs without VSync were slower in the close view.

## Timing

The tables give the rate of new camera frames published by LAMYNUS. A displayed revision is counted once. Timings in milliseconds use integer event timestamps except for the GPU timer. Small deviations above 60 result from counting whole frames within a finite window. A gap over 33 ms may be visible as a hitch. This is an application measurement and cannot establish the exact display scan-out rate.

| Run | FPS | Median gap | p95 gap | Longest gap | Gaps >33 ms | Median GPU |
|---|---:|---:|---:|---:|---:|---:|
| Shaded 1.22×, before | 60.00 | 17 | 18 | 19 | 0 | 1.073 |
| Shaded 1.22×, after | 60.18 | 17 | 18 | 19 | 0 | 0.637 |
| Shaded repeat 1.22×, before | 60.18 | 17 | 18 | 20 | 0 | 1.138 |
| Shaded repeat 1.22×, after | 59.99 | 17 | 17 | 19 | 0 | 0.668 |
| Shaded 2.1×, before | 59.36 | 17 | 18 | 51 | 1 | 0.239 |
| Shaded 2.1×, after | 58.56 | 17 | 18 | 35 | 3 | 0.882 |
| Wireframe 1.22×, before | 60.03 | 17 | 18 | 20 | 0 | 0.757 |
| Wireframe 1.22×, after | 60.14 | 17 | 18 | 20 | 0 | 0.633 |
| Plastic 1.22×, before | 60.05 | 17 | 18 | 19 | 0 | 0.731 |
| Plastic 1.22×, after | 59.80 | 17 | 18 | 21 | 0 | 0.549 |

Three additional 2.1× replays per build follow. The intermediate build includes shading and resolve changes with the original 1 ms dispatch allowance.

| Run | FPS | Median gap | p95 gap | Longest gap | Gaps >33 ms | Median GPU |
|---|---:|---:|---:|---:|---:|---:|
| Before 1 | 60.13 | 17 | 18 | 20 | 0 | 1.285 |
| Before 2 | 59.10 | 17 | 18 | 35 | 4 | 0.627 |
| Before 3 | 59.89 | 17 | 18 | 21 | 0 | 0.569 |
| Smoothing only 1 | 56.78 | 17 | 19 | 55 | 14 | 0.813 |
| Smoothing only 2 | 58.39 | 17 | 18 | 63 | 10 | 0.345 |
| Smoothing only 3 | 59.40 | 17 | 18 | 34 | 3 | 0.353 |
| Final 1 | 59.26 | 17 | 18 | 50 | 2 | 0.760 |
| Final 2 | 59.97 | 17 | 18 | 19 | 0 | 0.817 |
| Final 3 | 59.55 | 17 | 18 | 34 | 4 | 0.792 |

## Observations and limits

* For the two full-ring Shaded passes, median viewport GPU time fell by 41% in each case. Overlay storage fell from 2,104,648 to 1,061,256 bytes (49.6%). The Shaded target, geometry and overlay preparation counters stayed constant during steady motion. The rate was already close to the 60 Hz goal before this work.
* In the four 2.1× passes the final version recorded 58.56–59.97 FPS and 9 intervals longer than 33 ms. The worst was 50 ms. The four baseline runs recorded 5 such gaps, with a 51 ms maximum. The intermediate build reached 63 ms. These data do not show a consistent improvement in close-up latency over the baseline. GPU times also vary between runs. Other builds shared the workstation and there was no controlled experiment isolating compositor, driver and scheduling effects.
* Live counters during motion retained 1300 × 888, quality Q0 and 4 samples. The eight final replays had no dropped log records or viewport preparation errors. For each run the held image and the settled image were identical in RGB. This rules out a visible change between those two captures at the same pose. It cannot exclude every momentary aliasing artifact while the eye is moving. The Wireframe viewport matched the original. An unrelated toolbar difference lies outside the viewport.
* On visual inspection the green shank and prongs no longer show the triangular pattern. The blue stones still show their facets. The construction grid is visible where it crosses the model. A coarse source mesh can still have a polygonal silhouette. No retessellation or change to the archive was applied.
* This is one real mesh fixture with the grid enabled on one GPU, using native-window input replay. Manual feel, high-DPI displays, heavier pavé assemblies and the other material modes need separate assessment. A useful next check is to correlate the remaining 2.1× gaps with present and wait timestamps during a physical drag on an idle desktop.

## Regression checks and local evidence

All local run names below are relative to `build/logs/`. The fixture stayed at its original SHA-256. The named release builds use `python tools/cargo_logged.py build --locked --release -p lamynus-app --config profile.release.package.lamynus-app.codegen-units=128 --bin lamynus -j 2` with the two existing worker hashes.

* Baseline with diagnostic replay, `cargo-20261230-023338-852764-39812.log`, binary SHA-256 `e8947d5140636536f4cef76d4266bbe7a847e76b3f58161719e601746b6cfb66`.
* Intermediate build, `cargo-20261230-024613-578286-22488.log`. Linking succeeded, but Windows denied removal of the running executable. The previous file was preserved and the linked dependency installed via a hard link with matching SHA-256 in `ring-release-install-1230.log`. No active session was closed.
* Final build, `cargo-20261230-030249-407421-30596.log`. Cargo exited successfully. Tested `target/release/lamynus.exe` SHA-256 `7ad41283dc385f980366bd800b90a262a330c3bbe1463dccc1b06b08a357736a`.
* Integration, `cargo-20261230-030256-082307-43384.log`, 104 passed across mesh fill, GPU navigation publication, viewport title menu, detail, maximize, deadlines, drag, lifecycle, precision and gems on curves. The first implementation failed the shared geometry reuse check. The corrected presentation cache passes it.
* Focused library tests, `cargo-20261230-030657-169363-12924.log`, 37 passed under `gpu_viewport::`, `navigation_audit::` and `frame_scheduler::`. Both runs used the logged test wrapper with `-j 2` and one test thread.
* Artifact retention, one Python test passed in `ring-pruning-tests-1230.log`.
* Timings and captures have prefixes `ring-pre1230-` (baseline), `ring-paced1230-` (final), `ring-close1230-pre`, `ring-close1230-new` and `ring-check1230-run` (additional close-ups). See `ring-checks-paced-1230.log` for image comparisons and `ring-tune1230-*` for VSync trials.
