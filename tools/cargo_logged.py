"""Run Cargo in the OM9 workspace and keep its console output in build/logs."""
from datetime import datetime
import os
from pathlib import Path
import subprocess
import sys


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
            return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
