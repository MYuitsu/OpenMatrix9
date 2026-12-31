# SPDX-License-Identifier: LGPL-2.1-or-later
"""Smoke-test the extracted standalone application and its system add-ons."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def smoke(app, addon_tool, system_addons):
    environment = {
        key: value for key, value in os.environ.items()
        if not key.upper().startswith(("LAMYNUS_", "DYLD_", "LD_"))
    }
    if os.name == "nt":
        system = Path(os.environ["SystemRoot"])
        environment["PATH"] = os.pathsep.join(map(str, [system / "System32", system]))
    else:
        environment["PATH"] = "/usr/bin:/bin"
    catalog = Path(__file__).resolve().parents[2] / "Resources/menu/layout.json"
    with tempfile.TemporaryDirectory(prefix="Lamynus bundle smoke ") as temporary:
        workspace = Path(temporary)
        environment["LAMYNUS_CONFIG_DIR"] = str(workspace / "config")

        def run(*args, input=None):
            result = subprocess.run(
                [str(arg) for arg in args], cwd=workspace, env=environment,
                input=input, capture_output=True, timeout=90,
            )
            if result.returncode:
                raise RuntimeError(
                    f"{args}: exit {result.returncode} {result.stdout[-1800:]!r} {result.stderr[-1800:]!r}"
                )
            return result.stdout

        project = workspace / "box.lamx"
        model = workspace / "box.3dm"
        reopened = workspace / "reopened.lamx"
        commands = [
            ("lamynus_new", {"name": "All-in-one smoke"}),
            ("lamynus_command", {"text": "Box 4 5 6"}),
            ("lamynus_save", {"path": str(project)}),
            ("lamynus_open", {"path": str(project)}),
            ("lamynus_state", {}),
        ]
        requests = [
            {"jsonrpc": "2.0", "id": i, "method": "tools/call",
             "params": {"name": name, "arguments": args}}
            for i, (name, args) in enumerate(commands, start=1)
        ]
        replies = run(app, "--mcp", input=b"".join(
            json.dumps(request).encode() + b"\n" for request in requests
        ))
        replies = [json.loads(line) for line in replies.splitlines()]
        if len(replies) != len(commands):
            raise RuntimeError(f"Incomplete Lamynus BRep replay: {len(replies)} replies")
        for (name, _), reply in zip(commands, replies):
            if "error" in reply or reply["result"].get("isError"):
                raise RuntimeError(f"Lamynus BRep replay failed at {name}: {reply!r}")
        state = json.loads(replies[-1]["result"]["content"][0]["text"])
        if not project.is_file() or state["objects_total"] != 1 or state["objects"][0]["kind"] != "Brep":
            raise RuntimeError(f"Expected a reopened Box BRep: {state!r}")

        magic = b"LAMX\r\n\x1a\n"
        data = project.read_bytes()
        if not data.startswith(magic):
            raise RuntimeError("The project has no LAMX signature")
        for name, payload in [("wrong.om9", data), ("renamed.lamx", b"OM9\0" + data[4:])]:
            invalid = workspace / name
            invalid.write_bytes(payload)
            result = subprocess.run([app, "--inspect", invalid], cwd=workspace, env=environment,
                                    capture_output=True, timeout=30)
            if result.returncode == 0 or invalid.read_bytes() != payload:
                raise RuntimeError(f"Invalid project accepted or modified: {name}")

        run(app, "--export-3dm", project, model)
        run(app, "--import-3dm", model, reopened)
        if model.stat().st_size == 0 or not reopened.read_bytes().startswith(magic):
            raise RuntimeError("Invalid 3DM round-trip")
        for addon in ("lamynus_matrix", "ring_sizes"):
            run(addon_tool, "--system", system_addons, "--config",
                workspace / "addon-test", "--catalog", catalog, "enable", addon, "--yes")
        if sys.platform == "darwin":
            print(run(app, "--smoke-geometry-clipboard").decode().strip())
        print("All-in-one smoke passed: LAMX signature and rejection checks, BRep save/open, native 3DM round-trip, Lamynus Jewelry and Ring Sizes")


if __name__ == "__main__":
    argument_parser = argparse.ArgumentParser(description=__doc__)
    argument_parser.add_argument("--app", type=Path, required=True)
    argument_parser.add_argument("--addon-tool", type=Path, required=True)
    argument_parser.add_argument("--system-addons", type=Path)
    options = argument_parser.parse_args()
    app = options.app.resolve(strict=True)
    system_addons = options.system_addons or app.parent / "addons"
    smoke(app, options.addon_tool.resolve(strict=True), system_addons.resolve(strict=True))
