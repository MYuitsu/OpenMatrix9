"""Freeze owned window-close slice; full File/codecs/RCORE gates stay open."""
import datetime as dt
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
RECEIPT = ROOT / "docs/validation/2026-10-14-owned-file-selection.json"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def source_paths():
    return {p for p in (ROOT / "standalone").rglob("*") if p.is_file()
            and "target" not in p.parts and p.suffix in {".rs", ".toml", ".lock", ".json", ".cpp", ".hpp"}} | set(
                (ROOT / "Resources/icons").rglob("*.svg")) | {
                    Path(__file__).resolve(), ROOT / "tools/validate_standalone_ui.py",
                    ROOT / "tools/validate_standalone_foundation.py",
                    ROOT / "native/CMakeLists.txt", ROOT / "rust/src/layers.rs", ROOT / "Resources/licenses/windows-0.62.2.txt"}


def main():
    before = {p: digest(p) for p in source_paths()}
    scratch = ROOT / "build/standalone-validation"
    scratch.mkdir(parents=True, exist_ok=True)
    commands = [
        ("format", ["cargo", "fmt", "--all", "--", "--check"]),
        ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "-j", "2", "--", "-D", "warnings"]),
    ]
    focused = [("lamynus-app", "layer_dialogs", 11), ("lamynus-app", "layer_widgets", 19),
               ("lamynus-app", "layer_controller", 9), ("lamynus-core", "lazy_layer_assignment", 1),
               ("lamynus-scene", "metadata_cache", 2), ("lamynus-scene", "instance_admission", 1),
               ("lamynus-app", "scene_allocation_peak", 1), ("lamynus-app", "viewport_title_menu", 17), ("lamynus-app", "file_lifecycle", 20), ("lamynus-app", "file_widgets", 21),
               ("lamynus-core", "coordinator_held_startup", 1), ("lamynus-app", "file_lifecycle_cold", 1)]
    commands += [(name, ["cargo", "test", "--locked", "-j", "2", "-p", package, "--test", name, "--", "--nocapture"])
                 for package, name, _ in focused]
    unit_focused = [("lamynus-app", "layer_replay_guards", "ui::layer_dialog_audit::tests", 4),
                    ("lamynus-app", "file_native_error_ui", "ui::files::tests", 3),
                    ("lamynus-native-owner", "file_native_adapter", "file_dialog::tests", 4),
                    ("lamynus-native-owner", "root_close_guard", "dialog_probe::tests::root_close_refuses", 1),
                    ("lamynus-native-owner", "native_accept_guard", "dialog_probe::tests::accept_probe", 1),
                    ("lamynus-app", "native_selection_guards", "ui::file_success_audit::tests", 2)]
    commands += [(name, ["cargo", "test", "--locked", "-j", "2", "-p", package, "--lib", pattern, "--", "--nocapture"])
                 for package,name,pattern,_ in unit_focused]
    commands += [("workspace", ["cargo", "test", "--workspace", "--locked", "-j", "2", "--", "--nocapture"]),
                 ("release", ["cargo", "build", "--release", "--locked", "-j", "2", "-p", "lamynus-app", "--bin", "lamynus"])]
    ui_modes = [("--file-success", "owned-file-selection-success", 5), ("--startup-file", "owned-file-selection-startup", 3), ("--file-close", "owned-file-selection-wm-native", 11), ("--files", "owned-file-selection-native", 8), ("--layer-dialogs", "owned-file-selection-layer-dialogs-regression", 10),
                ("--layers", "owned-file-selection-layers-regression", 13),
                ("--viewport-menu", "owned-file-selection-viewport-regression", 6)]
    runs, cold, scene_peaks, modal_peaks = [], [], [], []
    for name, command in commands:
        result = subprocess.run(["rtk", "proxy", *command], cwd=ROOT / "standalone", capture_output=True, timeout=300)
        output = result.stdout.decode("utf-8") + result.stderr.decode("utf-8", errors="replace")
        log = scratch / f"owned-file-selection-{name}.log"
        log.write_text(output, encoding="utf-8")
        if result.returncode:
            raise RuntimeError(output)
        counts = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", output)
        assert all(int(failed) == 0 for _, failed, _ in counts)
        runs.append({"name": name, "command": ["rtk", "proxy", *command],
                     "passed": sum(int(p) for p, _, _ in counts), "ignored": sum(int(i) for _, _, i in counts),
                     "suites": len(counts), "log": {"path": log.relative_to(ROOT).as_posix(), "sha256": digest(log)}})
        if name == "workspace":
            cold = [json.loads(line.split("LAMYNUS_LAYER_RECEIPT ", 1)[1]) for line in output.splitlines()
                    if "LAMYNUS_LAYER_RECEIPT " in line]
            cold += [json.loads(line.split("LAMYNUS_FILE_RECEIPT ", 1)[1]) for line in output.splitlines()
                     if "LAMYNUS_FILE_RECEIPT " in line]
        for match in re.finditer(r"LAMYNUS_SCENE_PEAK nested_leaves=(\d+) nested_peak=(\d+) nested_limit=(\d+) cloud_points=(\d+) cloud_peak=(\d+) cloud_limit=(\d+)", output):
            leaves, nested, nested_limit, points, cloud, cloud_limit = map(int, match.groups())
            assert leaves == 4096 and points == 65537 and nested <= nested_limit and cloud <= cloud_limit
            scene_peaks.append({"run": name, "nested_leaves": leaves, "nested_peak": nested,
                                "nested_limit": nested_limit, "cloud_points": points, "cloud_peak": cloud,
                                "cloud_limit": cloud_limit, "allocator": "test_only_forced_moving_System_realloc"})
        for match in re.finditer(r"LAMYNUS_MODAL_PEAK publication_peak=(\d+) publication_limit=(\d+) hidden_roots=(\d+) label_bytes=(\d+) snapshot_peak=(\d+) snapshot_limit=(\d+) refused=true epoch_unchanged=true", output):
            publication, limit, roots, label_bytes, snapshot, snapshot_limit = map(int, match.groups())
            assert publication <= limit and snapshot <= snapshot_limit and roots == 1000 and label_bytes == 8192
            modal_peaks.append({"run": name, "publication_peak": publication, "publication_limit": limit,
                                "hidden_roots": roots, "label_bytes": label_bytes, "snapshot_peak": snapshot,
                                "snapshot_limit": snapshot_limit, "refused": True, "epoch_unchanged": True})
        print(json.dumps({"step": name, "passed": runs[-1]["passed"], "ignored": runs[-1]["ignored"]}), flush=True)
    by_name = {row["name"]: row for row in runs}
    assert all(by_name[name]["passed"] == count for _, name, count in focused)
    assert all(by_name[name]["passed"] == count for _,name,_,count in unit_focused)
    assert by_name["workspace"]["passed"] == 498 and by_name["workspace"]["ignored"] == 24
    assert len(cold) == 7 and all(row["exited"] and row["active_processes"] == 0 for row in cold)
    assert {row["run"] for row in scene_peaks} == {"scene_allocation_peak", "workspace"} and len(scene_peaks) == 2
    assert {row["run"] for row in modal_peaks} == {"scene_allocation_peak", "workspace"} and len(modal_peaks) == 2
    binary = ROOT / "target/release/lamynus.exe"
    binary_sha = digest(binary)
    native_ui = []
    startup_fixture = None
    selected_cold = None
    for mode, name, expected in ui_modes:
        directory = f"docs/validation/2026-10-14-{name}"
        command = ["rtk", "proxy", "python", "tools/validate_standalone_ui.py", mode]
        if mode == "--startup-file":
            assert startup_fixture is not None
            command.append(str(ROOT / startup_fixture["path"]))
        command += ["--output", directory]
        result = subprocess.run(command, cwd=ROOT, capture_output=True, timeout=90)
        if result.returncode:
            raise RuntimeError(result.stdout.decode(errors="replace") + result.stderr.decode(errors="replace"))
        path = ROOT / directory / "ui-receipt.json"
        ui = json.loads(path.read_text(encoding="utf-8"))
        assert len(ui["checks"]) == expected and ui["native_window_observed"] and not ui["children"]
        assert not ui["goal_complete"] and ui["binary"]["sha256"] == binary_sha
        assert all(before[ROOT / row["path"]] == row["sha256"] for row in ui["sources"])
        assert digest(ROOT / ui["screenshot"]["path"]) == ui["screenshot"]["sha256"]
        if mode == "--layer-dialogs":
            assert {row["dialog"] for row in ui["dialog_screenshots"]} == {"rename", "color", "selective-show"}
            assert len(ui["dialog_capture_metrics"]) == 3 and all(row["saved"] for row in ui["dialog_capture_metrics"])
            for row in ui["dialog_screenshots"]:
                assert row["size"] == [1600, 1000] and digest(ROOT / row["path"]) == row["sha256"]
        if mode == "--file-success":
            startup_fixture = ui["native_selected_archive"]
            selected_cold = ui["native_selected_cold_inspect"]
            assert digest(ROOT / startup_fixture["path"]) == startup_fixture["sha256"]
            assert digest(ROOT / ui["native_original_archive"]["path"]) == ui["original_saved_archive_sha256"]
        if mode == "--startup-file":
            assert ui["native_startup_fixture"] == startup_fixture
            assert ui["native_startup_cold_inspect"] == selected_cold
        native_ui.append({"path": path.relative_to(ROOT).as_posix(), "sha256": digest(path), "checks": expected,
                          "binary": ui["binary"], "screenshot": ui["screenshot"],
                          "dialog_screenshots": ui["dialog_screenshots"],
                          "loaded_modules": len(ui["loaded_modules"]), "children": ui["children"], "selected_archive": ui.get("native_selected_archive"), "original_archive": ui.get("native_original_archive"), "startup_fixture": ui.get("native_startup_fixture")})
        print(result.stdout.decode().strip(), flush=True)
    assert digest(binary) == binary_sha and source_paths() == set(before)
    assert all(digest(path) == sha for path, sha in before.items()), "source changed during verification"
    receipt = {"schema_version": 1, "status": "validated_owned_file_native_selection_startup_slice",
               "measured_at": dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"),
               "goal_complete": False, "full_layers_acceptance": False, "full_file_acceptance": False, "file_ui_connected": True,
               "workspace_passed": by_name["workspace"]["passed"], "workspace_ignored": by_name["workspace"]["ignored"],
               "focused_tests": sum(count for _, _, count in focused) + sum(count for _,_,_,count in unit_focused), "focused_checks_are_workspace_subset": True, "native_successful_selection_verified": True, "native_clean_startup_verified": True, "close_intent_connected": True, "native_wm_close_requests": 2,
               "runs": runs, "scene_allocation_peaks": scene_peaks, "modal_allocation_peaks": modal_peaks,
               "cold_fixtures": cold, "cold_lamynus_processes": len(cold), "native_ui": native_ui,
               "source_sha256": {p.relative_to(ROOT).as_posix(): sha for p, sha in sorted(before.items())},
               "limitations": ["Owned dirty close is connected in UI and minimized logic; native WM_CLOSE/Cancel and Save then chooser Cancel measured. Native Discard/Save-success shutdown remains unmeasured; native OS successful selection/owned overwrite has separate measured replay.",
                               "Actual three Windows selected paths, SaveAs alternate-path adoption/owned overwrite, cold inspection and native --ui clean startup measured; no scripted path is treated as an OS selection. Missing-module native startup, complete view/material persistence and .3dm remain pending.",
                               "No fresh SDK jobs; previous SDK evidence retains historical source checkpoints.",
                               "Global egui/GPU caches, async capture cancellation, broad OS IME/DPI, latency and full Layers/M9IMG/RCORE gates remain open."]}
    RECEIPT.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"status": receipt["status"], "workspace": receipt["workspace_passed"],
                      "focused_subset": receipt["focused_tests"], "native_checks": [5, 3, 11, 8, 10, 13, 6],
                      "cold_lamynus_processes": len(cold), "goal_complete": False}))


if __name__ == "__main__":
    main()
