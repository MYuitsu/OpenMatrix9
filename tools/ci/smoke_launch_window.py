# SPDX-License-Identifier: LGPL-2.1-or-later
"""Open the packaged lamynus.exe with its window and fail when it does not stay up.

The headless smoke (--mcp) never creates a window, so a crash in window creation
or in the first UI frames used to pass CI. This starts the real UI from the
extracted all-in-one (with its system add-ons), on the build machine's software
adapter, and requires the process to be alive after the wait.
"""
import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--app", required=True)
    parser.add_argument("--seconds", type=float, default=25.0)
    options = parser.parse_args()
    app = Path(options.app).resolve()
    with tempfile.TemporaryDirectory(prefix="lamynus-launch-") as home:
        environment = dict(os.environ)
        environment.update({
            "APPDATA": home,
            "LOCALAPPDATA": home,
            "LAMYNUS_SMOKE_SOFTWARE_GPU": "1",
            "LAMYNUS_STARTUP_DIALOG": "0",
            "RUST_BACKTRACE": "1",
        })
        log = Path(home) / "stderr.txt"
        with open(log, "wb") as stderr:
            process = subprocess.Popen([str(app)], cwd=app.parent, env=environment,
                                       stdout=subprocess.DEVNULL, stderr=stderr)
            deadline = time.monotonic() + options.seconds
            while time.monotonic() < deadline and process.poll() is None:
                time.sleep(0.5)
            code = process.poll()
            if code is None:
                process.kill()
                process.wait(timeout=30)
        text = log.read_text(encoding="utf-8", errors="replace")
        receipt = Path(home) / "Lamynus" / "startup-failure.json"
        receipt_text = receipt.read_text(encoding="utf-8", errors="replace") if receipt.exists() else ""
        if code is not None:
            print(f"lamynus.exe closed after start with exit {code}", file=sys.stderr)
            print(text[-6000:], file=sys.stderr)
            print(receipt_text, file=sys.stderr)
            return 1
        if "panicked" in text:
            print("lamynus.exe panicked while starting", file=sys.stderr)
            print(text[-6000:], file=sys.stderr)
            return 1
        print(json.dumps({"launch": "ok", "seconds": options.seconds}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
