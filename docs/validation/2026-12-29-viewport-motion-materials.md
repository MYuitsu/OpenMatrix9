# Viewport motion, materials and closure inspection · 2026-12-29

The standalone viewport keeps Light and High at native pixel size and 4× MSAA during normal navigation. Previously Light requested Q2 on every drag, scaled each dimension to 70% and used one sample. The scheduler starts at 60 Hz and can reduce its rate to 30 or 24 Hz under sustained load. CPU and GPU work retain a one-period budget. Frame arrival times must span at least one and a half periods to count as skipped refreshes. This avoids downshifting on small alternating early and late VSync intervals. Fixed 24, 30 and 60 Hz settings remain available through `LAMYNUS_FRAME_HZ`. The displayed grid uses screen-space triangle strips with filtered one-pixel coverage, near clipping and depth testing. It retains its finite CPlane coordinates and snap behavior. Light now requests 0.03 mm linear and 0.35 rad angular deflection when generating display meshes, formerly 0.10 mm and 0.50 rad. High remains at 0.01 mm and 0.30 rad. This changes display tessellation only. Angular speed and exact CAD tolerances remain unchanged. Existing display caches and imported meshes do not gain detail automatically. To refresh a supported BRep, switch to High detail and let remeshing finish. Return to Light if desired.

## Using the modes

Choose the active view's title menu or Display dropdown. The commands below route to the same view action. Each mode has its own grid preference. F7 toggles the active view only.

| View | CMD | Behavior |
| --- | --- | --- |
| Ghosted | Ghosted, Ghost | Existing translucent faces with visible rear wires |
| X-Ray | XRay, X-Ray | Low-opacity cyan faces, stronger near silhouettes, through wires |
| Plastic | Plastic | Broad soft highlights |
| Shiny Plastic | ShinyPlastic | Narrow highlights, soft studio reflection and rim |
| Artistic | Artistic, Aristic | Warm stepped tones with dark contours |
| Ice | Ice | Frosted blue, partially transparent faces with bright rims |
| Render View | RenderView, Rendered | GPU preview during navigation, OptiX soft shadows when still and supported |
| False Object | FalseObject | Red for surfaces or non-solid results, teal for closed solids, amber when classification is unavailable |

Material and diagnostic views retain actual curves and selected wires while omitting unselected surface guides. Opaque modes use the same snap occlusion policy as Shaded. The geometry, selection sources and Undo history remain independent of mode. Transparency uses an approximation and overlapping transparent faces can show ordering artifacts. These are LAMYNUS materials, with no claim of reference renderer parity.

## False Object

The presentation worker uses the document's leaf entity and revision. NURBS surfaces remain surfaces. A measured BRep must be closed, contain a solid, have no naked edges and have nonzero volume. Native 3DM BReps use the existing conversion and measurement adapter when tolerance is available. Mesh checks reuse the volume routine, which can weld coincident vertices at its existing quantization threshold. Results are cached for the scene batch. This is a closure aid. It does not certify self-intersections, manufacturing tolerances or printability. Unknown results must be inspected separately. A new diagnostic batch can take longer on large documents. The source geometry is never repaired or replaced by this mode.

## GPU boundary and reproduction

The Windows x64 build uses [NVIDIA OptiX headers](https://github.com/NVIDIA/optix-dev/tree/v9.0.0) from `OPTIX_ROOT/include` or `%LOCALAPPDATA%/LAMYNUS-SDKs/optix-dev-9.0.0/include` and `CUDA_PATH` when installed. This run used the external SDK checkout at tag v9.0.0, commit fff65c2a7c592f1ea5f1661ad7d2381cf965f9bd, CUDA 13.0.88 and NVIDIA driver 621.40. No SDK headers or libraries were copied into the repository. Without the SDK the GPU material preview stays available. The viewport reports whether OptiX shadows are active or why preview is being used.

Safe Rust owns the queue, snapshot, transform and camera conversion, size bounds, cancellation of queued stale work, GPU upload and publication. The native exception is the CUDA driver and OptiX API bridge in `native/optix`, including device programs compiled to PTX by nvcc. It uses the first CUDA device. The synchronous C ABI accepts contiguous triangle triples and 15 camera floats, returns a one-byte-per-pixel visibility map or an error, retains no Rust pointers and releases native GPU resources in the adapter. Driver code and FFI remain outside Rust's safety guarantees. The OptiX worker uses primary intersections and 16 visibility rays toward a finite light, with raster shading and antialiasing in wgpu. This is hybrid rendering. Indirect illumination, refraction and offline path tracing are outside this pass. The current limits are two million display triangles and 16,777,216 pixels per job. Oversize scenes, edits in progress and missing device support keep a GPU preview. Shadows only apply to the corresponding immutable scene, camera, preview, mode and target size.

## Evidence

Windows checkout based on `5205a43d4`, default OCCT features, existing target directory. Debug tests used `RUST_MIN_STACK=33554432` after the default test stack overflowed during surface snap refinement. The initial Windows bridge link needed the additional Advapi32 import for NVIDIA's loader.

```powershell
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-render --lib shadow_moves -- --ignored --nocapture
rtk proxy python tools/cargo_logged.py test -j 2 -p lamynus-app --test viewport_title_menu --test viewport_detail --test navigation_deadlines --test gpu_navigation_publication -- --test-threads=1 --nocapture
rtk proxy python tools/cargo_logged.py build --locked --release -p lamynus-app --config profile.release.package.lamynus-app.codegen-units=128 --bin lamynus -j 2
```

- The OptiX blocker test measured 1,598 shadow pixels at 128 × 128. The unobstructed plane was fully lit. The GPU navigation suite ran with `LAMYNUS_REQUIRE_OPTIX=1` to assert actual activation on this machine.
- The UI test exercises dropdown and command input, renders overlapping objects and checks a neighboring viewport. The closure fixture samples the colors of a NURBS patch, an uncapped OCCT pipe with measured naked edges, an open triangle mesh and a closed OCCT sphere. Reproducible local images are in `build/logs/viewport-*.png`.
- Physical mouse feel, display scan-out, large jewelry assemblies, multiple GPUs and imported 3DM closure cases still need manual review.

### Test runs

The final suite results cover 203 distinct Rust tests. Repeated tests are counted once.

| Checks | Passed | Local logs under `build/logs/` |
| --- | ---: | --- |
| App integration, 12 suites covering navigation, GPU publication, options, layouts, detail and menu | 107 | `cargo-20261229-213635-998767-35328.log` |
| Frame scheduler | 4 | `cargo-20261229-214100-160093-40700.log` |
| Scene | 51 | `cargo-20261229-212512-806489-41088.log` |
| Renderer including the ignored GPU test | 41 | `cargo-20261229-212909-579334-33720.log` |

An earlier renderer run failed once at `meshlet.rs:592`. Its existing measurement test assumes every group has a second LOD even though boundary locks can stop simplification. The full suite passed on rerun without editing that code. The active viewport uses `build_meshlets` and does not index the level array in the test. An overlapping UI test run initially locked its own executable on Windows. The final rerun completed after the other test exited.

Light produced 3,324 triangles for two spheres and 2,770 for the union, up from 1,032 and 876. High produced 10,016 and 8,264. The profile test compares exact source for the original sphere, measures union volume, bounds, closure and naked edges, and checks undo, redo and profile changes. The image tests save `viewport-materials.png`, `viewport-inspection.png` and `viewport-open-closed.png` in the log directory.

The public source audit passed. Its 11 Python unit tests expect a different filename for the already present approved reference guide. Seven initially errored. All passed with a temporary hard link after verifying the size and SHA-256 against the audit whitelist. The link was removed and the original preserved.

### Native pointer replay

The benchmark uses the normal frame clock with `LAMYNUS_FRAME_HZ` unset, Vulkan on RTX 3060, Light, Shaded, the four-pane layout and the Perspective camera. Set `LAMYNUS_SPHERE_BOOLEAN_AUDIT=light`, `LAMYNUS_SPHERE_BOOLEAN_AUDIT_PAIRS=1`, `LAMYNUS_SPHERE_BOOLEAN_AUDIT_POINTER=1`, `LAMYNUS_SPHERE_BOOLEAN_AUDIT_DISPLAY=shaded`, `LAMYNUS_STARTUP_DIALOG=0` and `LAMYNUS_INTERACTION_LOG` to a fresh JSONL file. Start the release binary with an empty document and use `tools.benchmark_sphere_viewport.analyze` on the log. Report steady fresh published camera frames per second. An idle redraw was needed to end the old replay after movement finished. The opt-in harness now requests its next redraw during the UI pass. Earlier incomplete probes were excluded.

| Native motion measurement | Previous release | Updated release |
| --- | ---: | ---: |
| Two spheres, published FPS | 30.11 | 59.94 |
| Boolean union, published FPS | 30.10 | 59.95 |
| Median encoded interval for both cases | 33 ms | 17 ms |
| 95th percentile encoded interval, spheres / union | 39 / 34 ms | 18 / 18 ms |
| Moving target | 454 × 310, 1 sample | 649 × 443, 4 samples |
| Perspective target builds across replay | 8 | 1 |
| Median GPU time, spheres / union | 0.135 / 0.133 ms | 0.650 / 0.639 ms |

The increased GPU cost stayed under a millisecond on this small fixture. Both native runs measured 883.572934 mm³ (rounded) after union. These are app publication rates from synthetic input, with no measurement of panel scan-out or latency from a physical mouse. A larger window or heavier model may run slower.

Local logs are `orbit-prior-final-1229.jsonl`, `orbit-release-1229.jsonl` and `cargo-20261229-213631-078760-22704.log`. The previous executable had SHA-256 `43331462429cb95f3a02235805608a1c3e5a5bc41ca631ce77a29989068663d6`. The updated executable has SHA-256 `f4fb9d1d514d12aadb961b6aa80df4221001303c6a796fc986600c3f4a3104ab`.

### Sixteen-object check

A second replay with eight pairs exposed a premature drop to 30 and 24 Hz when presentation intervals varied even with fast GPU work. The intermediate build published 43.12 FPS during orbit and 25.49 with all sixteen selected. Forcing 60 Hz on that build yielded 59.13 and 59.43. After changing jitter detection, the automatic clock stayed at 60 Hz, with 59.95 FPS for both phases and 59.94 FPS after union. Moving targets remained 649 × 443 with four samples throughout these phases. Logs are `orbit-light-16-1229.jsonl`, `orbit-light-16-fixed60-1229.jsonl` and `orbit-release-16-1229.jsonl`.

These are phase measurements only. The multi-pair analyzer requires steady motion even during a pending Boolean. That phase lasted 800 ms on the final run, shorter than its 1,250 ms exclusion window, so no full multi-pair benchmark pass is claimed. The reported rates count distinct Perspective published frame IDs from `nav_frame` over each steady stage, excluding its first 1,000 ms and final 250 ms, following the analyzer. Both final replays reached `sphere_audit_end` and closed without intervention.
