# Build and validation

Install the published package using the detailed [English](../README.en.md#installation)
or [Vietnamese](../README.vi.md#installation) instructions. Developer builds use
the [shared SDK and plugin-only target](build-windows.md). A standalone native
module requires a matching SDK/ABI; an installer runtime alone is insufficient to build it.

The runtime does not require commercial CAD installations, proprietary resource
archives, private manuals or this developer's filesystem paths.

## Rust and source checks

Requires Rust with edition 2024 support and Python 3.10 or newer:

```text
cargo test --manifest-path rust/Cargo.toml
python -m unittest discover -s tools/tests
python tools/export_menu_assets.py --help
python tools/public_source_audit.py
```

The runtime and icon catalog tools use `Resources/menu/layout.json`.
The offline reference exporter can also read an explicitly supplied legacy INI.
Use the authored SVG catalog for distribution. Legacy reference-export modes
can write original or recolored bitmaps to the chosen output directory.

## FreeCAD integration

Reuse the matching FreeCAD source/build SDK and configure only the standalone
Lamynus plugin on Windows. Requirements include Cargo, CMake, a supported C++23 compiler,
the FreeCAD SDK, Qt6, Python and Open CASCADE dependencies.
In the maintained workspace, use `build/build-lamynus-plugin.ps1` and
`build/run-lamynus-plugin.ps1` from the FreeCAD workspace root; keep plugin outputs separate.

Standalone SDK configuration accepts these caller-provided paths:

```text
cmake -S . -B build/native -G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo -DFREECAD_SOURCE_DIR=<FreeCAD-source> -DFREECAD_SDK_BUILD=<matching-FreeCAD-build> -DFREECAD_DEPENDENCY_PREFIX=<dependency-prefix> -DLAMYNUS_RUNTIME_ROOT=<separate-plugin-runtime> -DLAMYNUS_RUNTIME_OUTPUT_DIR=<separate-plugin-runtime>/bin
cmake --build build/native --target LamynusGui
```

Use the compiler/toolchain environment that built the SDK. The standalone
configuration currently assumes Windows SDK library naming. openNURBS is fetched
from its public upstream at a pinned commit; retain its distribution notices.

Reuse each checkout's plugin cache. Rebuild the FreeCAD host only for core,
generated-header, ABI or matching dependency/toolchain changes.

The resource copy step does not remove stale installed files from a previous
version. Install into a clean module resource directory or remove old resources
after keeping any needed private backups.

## Native icon checks

Pass explicit executable and dependency paths:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tests/run_menu_smoke.ps1 -FreeCADExe <FreeCAD-executable> -DependencyPrefix <dependency-prefix> -Macro public_icons_smoke.FCMacro -TimeoutSeconds 60
```

This checks all 510 bindings, manifest hashes, Qt loading at 32px/523px, actual
menu button images, disabled palettes, auxiliary controls and the authored F6
configuration. Runtime artifacts are created under ignored `build/`.

Some 3DM integration tests require locally supplied models or native test
generators. Private ring samples have been excluded from this public source;
their tests are not evidence from a clean public checkout without such inputs.
The native test CMake project enables ring/unmeshed sample tests only when the
caller supplies `LAMYNUS_RING_FIXTURE`/`LAMYNUS_UNMESHED_FIXTURE`. The inventory stability
macro requires `LAMYNUS_3DM_FIXTURE`; no private sample path is embedded.

Before distributing binaries, review the complete dependency licenses and
provide all required source and notices. The source audit does not do that work.
