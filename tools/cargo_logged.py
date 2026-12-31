"""Run Cargo in the Lamynus workspace and keep its console output in build/logs."""
from datetime import datetime
import os
from pathlib import Path
import subprocess
import sys


def default_debug_run(args):
    """Ignore test-program arguments and skip non-default Cargo outputs."""
    flags = args[:args.index("--")] if "--" in args else args
    if not flags or flags[0] not in ("build", "test") or os.environ.get("CARGO_TARGET_DIR"):
        return False
    return not any(a in ("--release", "-r", "--profile", "--target", "--target-dir")
                   or a.startswith(("--target-dir=", "--profile=", "--target=")) for a in flags)


def main(args):
    root = Path(__file__).resolve().parents[1]
    logs = root / "build" / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S-%f")
    path = logs / f"cargo-{stamp}-{os.getpid()}.log"
    command = ["cargo", *args]
    print(f"Cargo log: {path}", file=sys.stderr, flush=True)
    with path.open("xb") as log:
        log.write((subprocess.list2cmdline(command) + "\n").encode("utf-8"))
        log.flush()
        with subprocess.Popen(command, cwd=root, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT) as child:
            for line in child.stdout:
                log.write(line)
                log.flush()
                sys.stdout.buffer.write(line)
                sys.stdout.buffer.flush()
            status = child.wait()
            log.write(f"\nCargo exit code: {status}\n".encode("ascii"))
        if os.name == "nt" and status == 0 and default_debug_run(args):
            # Keep Cargo's exit code, including when another build prevents maintenance.
            log.flush()
            try:
                result = subprocess.run(
                    [sys.executable, str(root / "tools/lamynus_build_storage.py"), "--apply"],
                    cwd=root, stdout=log, stderr=subprocess.STDOUT,
                )
                if result.returncode:
                    print(f"Storage maintenance incomplete. See {path}", file=sys.stderr)
            except OSError as exc:
                print(f"Storage maintenance unavailable: {exc}", file=sys.stderr)
        return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
