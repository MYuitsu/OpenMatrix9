# Install Lamynus with official FreeCAD

> **Legacy FreeCAD edition.** The repository has moved to [Lamynus](https://github.com/MYuitsu/Lamynus/releases). Previously released launchers may miss updates. Check the release page directly for packages and checksums.

This experimental package targets **Windows x64 and official FreeCAD 1.1.4**, with Python 3.11, Qt 6.8.3 and OCCT 7.8.1. You do not need the FreeCAD source, Rust or Visual Studio to use it.

## Automatic installation and Desktop icon (recommended)

1. Install the Windows x64 build from the **[official FreeCAD 1.1.4 release](https://github.com/FreeCAD/FreeCAD/releases/tag/1.1.4)** and open FreeCAD once. Check Help → About FreeCAD for **1.1.4**; its folder may simply be named `FreeCAD 1.1`.
2. Open the **[Releases page](https://github.com/MYuitsu/Lamynus/releases)**. Find **0.3.5-202610121520**, expand **Assets**, and download **Lamynus-0.3.5-202610121520-SetupLauncher-Windows-x64.zip**.
3. Extract the SetupLauncher ZIP into a folder. Keep the bundled **Lamynus** folder, **launcher-manifest.json** and **Start-Lamynus** files together, then double-click **Start-Lamynus.cmd**. The launcher reads the extracted Lamynus folder.

The launcher installs or updates Lamynus in `%APPDATA%\FreeCAD\v1-1\Mod\Lamynus`, creates **Lamynus** shortcuts on Desktop and in Start Menu, and opens the workbench. Use the Desktop icon afterwards; the extracted folder is no longer needed. No Administrator access, FreeCAD source, Rust or Visual Studio is required.

Download **SHA256SUMS.txt** from the same release to check package integrity. The SetupLauncher ZIP installs automatically; the FreeCAD-1.1.4 ZIP is for manual plugin installation. Source code downloads and Actions artifacts are unnecessary for installation.

To update, extract a new SetupLauncher bundle and run its Start-Lamynus.cmd. Previous modules are backed up outside `Mod` in `v1-1\Lamynus-backups`; an unchanged module is not recopied. Save and close the FreeCAD instance using this installation when its plugin needs replacing. Incomplete packages or failed cache updates preserve the previous installation. Logs are in `v1-1\Lamynus-launcher`.

The launcher checks published GitHub releases in the background at startup. It prompts once for a newer application version or launcher revision with a download-page link; network errors do not prevent startup. Candidate branch artifacts do not appear through that release checker. Download and install updates explicitly; launcher-only updates do not recopy the plugin. Status is in `Lamynus-launcher\update-check.json`.

## Manual installation

**Updated launcher in source / r2:** checks GitHub only once when opening Lamynus through its icon or Start-Lamynus.cmd. There is no periodic background monitoring. Click **Update** to download, verify checksums and install automatically; save and close Lamynus when asked, then it installs and reopens with the same host/profile. **Later** offers the update on the next start; **Cancel** retains the installed version. See [launcher instructions](launcher/README.md). Existing published ZIPs retain their original launcher; install the new r2 launcher bundle once to enable automatic download/install. Existing release assets have not been replaced.

1. Download the Windows x64 installer from the [official FreeCAD 1.1.4 release](https://github.com/FreeCAD/FreeCAD/releases/tag/1.1.4). Install and start FreeCAD once. Check Help → About FreeCAD: **1.1.4**. The installation directory may simply be named `FreeCAD 1.1`.
2. Close FreeCAD before replacing a plugin.
3. Download **Lamynus-0.3.5-202610121520-FreeCAD-1.1.4-Windows-x64.zip** under **Assets** on the [Releases page](https://github.com/MYuitsu/Lamynus/releases) and extract its **Lamynus** folder.
4. Press **Win + R**, enter `%APPDATA%\FreeCAD\v1-1\Mod` and create the directory if needed. Place **Lamynus** inside it. Move an older installation outside `Mod` as a backup first.
5. Restart your installed FreeCAD and select **Lamynus** from the workbench selector.

The required layout is:

```text
%APPDATA%\FreeCAD\v1-1\Mod\Lamynus\
    Init.py
    InitGui.py
    ThreeDm.py
    Resources\
    bin\LamynusGui.pyd
    bin\LamynusThreeDmImportWorker.exe
```

Avoid nesting `Lamynus\Lamynus`. Keep the plugin in the user directory; do not replace files in `Program Files`. Administrator privileges are not needed to use Lamynus.

For a quick check, create a document, draw a Line, then Undo and Redo. The Layers panel provides the 32-color palette and supported lock/visibility controls. Disabled menu entries indicate commands still being ported.

Use Copy/Paste for selected geometry and Copy Session for the full layer table, including empty layers, colors, locks/visibility and the active layer. 3DM import/export and FreeCAD FCStd project saving are also available. Leave the system clipboard unchanged during a transfer.

The Matrix diagnostic scripts in the source are development tools, not installation steps. Lamynus is a FreeCAD workbench; this package does not install a Matrix `.rhp` or a production Matrix-side receiver.

## Historical v0.0.3 scope and continuing host limits

The following limits describe the published v0.0.3 checkpoint. The Gumball candidate has its own native validation; consult the exact commit's Action for its stock CI result. These historical notes do not certify that candidate.

- v0.0.3 adds the public CI build and latest launcher to the official-host compatibility introduced in v0.0.2. CI scope and remaining historical tooling failures are documented in [build validation](docs/validation/2026-10-11-release003-ci.md). Earlier Rhino/Matrix development reports are historical evidence, not a full recertification of this stock build.
- Full openNURBS, all jewelry algorithms and production Matrix palette/lock handoff are not fully accepted yet.
- Finish or cancel a modeling command before changing documents. Official FreeCAD 1.1 can commit a draft in one document when a transaction begins in another; the verified workflow uses one active document.
- Advanced workflows requiring patched development FreeCAD core, including Hatch `PropertyFileIncluded` copy, are not certified on the stock host.
- The 0.0.1 native module targets development FreeCAD 27.1 and cannot be interchanged with this 0.0.3 stock module.

If the workbench is missing, check the exact host version, the versioned user directory, extracted layout and both binaries in `bin`, then restart FreeCAD. Open View → Panels → Report view for load errors. Do not copy DLLs from another FreeCAD version.

To uninstall, close FreeCAD and move Lamynus outside `Mod`; saved projects remain untouched. Compare downloaded file hashes with `SHA256SUMS.txt` from the same candidate artifact, or on the published [release page](https://github.com/MYuitsu/Lamynus/releases).

Versions use `aa.bb.cc-yyyyMMddhhmm`. The launcher compares the numeric triplet first, then the build timestamp, then a launcher revision for the identical application version. Legacy `aa.bb.cc` bundles remain supported. For candidate artifacts, choose the timestamped ZIP from the intended successful branch commit; for published bundles, match the release tag. The timestamp uses Asia/Saigon time; `aa` changes only at the user’s request, each completed specification increments `bb`, and each completed task increments `cc`.
