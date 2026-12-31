# Native viewport · 100,000 round gem instances

Windows, NVIDIA GeForce RTX 3060, Vulkan, Shaded Perspective at 1300 × 888, Light detail, 30 Hz application setting. Each run used a disposable LAMYNUS window with an independent document. The [audit](../../crates/lamynus-app/src/ui/sphere_boolean_audit/gem_scale.rs) uses 400 × 250 individually selectable roots, each referencing the same 1.50 × 0.93 mm Round Diamond mesh in a definition. Each gem has 302 triangles and 544 display edges. All measured frames reported 100,000 visible occurrences. The mesh pass used one draw call, excluding overlays.

The audit raises limits for its own controller to 4 GiB, 500,000 objects and 100 million points and nodes. Default document limits are unchanged. This is a render and selection workload, not a test of 100,000 independent cuts, importing a production model, or maximum document capacity.

## Observations

| Run | First publication, ms | Orbit FPS | Zoom FPS | Selection updates/s | Selection median, ms | Slowest selection, ms |
|---|---:|---:|---:|---:|---:|---:|
| gem_before | 27589.2 | 14.99 | 14.99 | 0.034 | 29583.36 | 32392.56 |
| gem_after | 733.2 | 19.99 | 19.98 | 6.921 | 133.45 | 199.85 |
| gem_repeat1 | 702.0 | 19.99 | 19.99 | 7.053 | 133.49 | 200.24 |
| gem_repeat2 | 716.7 | 19.98 | 19.99 | 7.053 | 133.41 | 200.13 |

The benchmark advances the camera on the native input hook and waits for the GPU viewport to publish the matching camera and selection revision before advancing again. Four warm-up steps precede 40 orbit and 40 zoom steps. FPS is completed updates divided by total timed seconds. This is a serialized update rate, not display scanout or a continuous mouse-drag trace. First publication includes fixture preparation. Each of six selections projects a position, runs scene picking and submits the hit to the controller. Selection time includes the wait for the updated viewport. It excludes OS mouse dispatch. The first optimized run spent 77.5 ms on the first pick and 1.5–2.8 ms on subsequent picks. No dropped records were reported.

## Implementation and limits

The shaded pass can reuse one indexed local edge list with per-instance transform and tint for at least 256 unselected occurrences of a shared round mesh. Selected gems keep separate preview and highlight geometry. Other meshes and Wireframe retain their ordinary paths. Opaque batches with identical geometry skip redundant sorting. Consecutive uses of the same leaf reuse gem style metadata. The small GPU regression tests selection, Wireframe and restoration of shaded pixels. Mixed assemblies, very large selections, different cuts, other adapters and physical monitor refresh were not benchmarked.

## Validation

184 distinct targeted Rust tests passed, one was ignored. The 14 overlapping navigation cases are counted once. The 30-case navigation suite and the gem curve viewport ran serially. No full workspace rerun is claimed for this change.

Build with `python tools/cargo_logged.py build --locked -p lamynus-app --bin lamynus --release -j 2`. Launch a disposable empty session with `LAMYNUS_GEM_SCALE_AUDIT=100000`, `LAMYNUS_SPHERE_BOOLEAN_AUDIT=light`, `LAMYNUS_STARTUP_DIALOG=0`, a separate `LAMYNUS_CONFIG_DIR` and a fresh `LAMYNUS_INTERACTION_LOG` path. The audit closes its own test window. Local logs under `build/logs` include the four JSONL runs named in the table, `gem-scale-results.json`, `cargo-20261213-225422-269081-39828.log`, `cargo-20261213-225837-441487-40308.log` and `cargo-20261213-225404-900826-38100.log`.

Release SHA-256 `415F422D328DA056B8B9F4636CF50229FD6CAFD35E87BE32EDF310386B88D74E`.
