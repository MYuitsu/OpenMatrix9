# File menu reference — 2026-11-19

The File menu follows the supplied screenshot order and groups, using authored LAMYNUS icons. Existing New/Open/Save/Save As, 3DM import/export, STL selected export and window close routes remain; unimplemented entries are disabled. Recent-file history and several reference icons are not implemented. This UI change does not alter geometry.

`CARGO_TARGET_DIR=L:/lamynus-target cargo check -j 2 -p lamynus-app --bin lamynus` passed. `python tools/public_source_audit.py` passed. `cargo test -j 2 -p lamynus-app --test chrome_actions file_menu` failed before compiling the app test: GemCutter implements a different instance of `lamynus_addon_abi::Interactive` in the existing addon dependency graph. No desktop or interaction validation was completed.

Next: resolve the addon ABI test build, run file_widgets menu interactions and inspect the desktop at supported window sizes.
