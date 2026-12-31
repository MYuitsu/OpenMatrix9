"""Measure headless Lamynus MCP round trips and check the resulting geometry counts."""
from pathlib import Path
from time import perf_counter_ns
import collections
import json
import os
import statistics
import sys
import tempfile
from lamynus_mcp_client import Client


def main():
    root = Path(__file__).resolve().parents[1]
    exe = root / "target/release/lamynus.exe"
    times = collections.defaultdict(list)
    with tempfile.TemporaryDirectory(prefix="lamynus-integration-bench-") as tmp:
        os.environ["LAMYNUS_CONFIG_DIR"] = tmp
        client = Client(str(exe))
        try:
            for iteration in range(22):
                def measure(name, operation, count):
                    begin = perf_counter_ns()
                    response = operation()
                    elapsed = (perf_counter_ns() - begin) / 1e6
                    state = client.state(0)["data"]
                    if response["is_error"] or state["objects_total"] != count or state["command"]["running"]:
                        raise RuntimeError((name, response, state))
                    if iteration >= 2:
                        times[name].append(elapsed)

                def command(text, count):
                    measure(text, lambda: client.command(text), count)

                measure("New", client.new, 0)
                command("Sphere 5", 1)
                command("Undo", 0)
                command("Redo", 1)
                command("SelAll", 1)
                measure("Sphere wireframe", lambda: client.command("ExtractWireframe"), 4)
                measure("Reset", client.new, 0)
                command("Box 4 5 6", 1)
                command("SelAll", 1)
                measure("Box wireframe", lambda: client.command("ExtractWireframe"), 25)
        finally:
            client.close()
    result = {}
    for name, values in times.items():
        ordered = sorted(values)
        result[name] = dict(samples=len(values), median_ms=round(statistics.median(values), 3),
                            p95_ms=round(ordered[(len(values)*95-1)//100], 3),
                            max_ms=round(max(values), 3))
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
