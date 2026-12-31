"""Minimal JSON-RPC stdio client for the headless Lamynus MCP server (`lamynus --mcp`).

Used by the command-checklist audit: it drives the same Controller as the
Command Line and reads typed geometry back, so a menu click and a typed command
can be compared without a window.
"""
import json
import subprocess
import os
from pathlib import Path

DEBUG_EXE = str(Path(os.environ.get("CARGO_TARGET_DIR", Path(__file__).resolve().parents[1] / "target")) / "debug/lamynus.exe")


class Client:
    def __init__(self, exe):
        self.proc = subprocess.Popen(
            [exe, "--mcp"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            encoding="utf-8",
        )
        self.next_id = 0
        self.call("initialize", {"protocolVersion": "2024-11-05", "capabilities": {}})

    def call(self, method, params):
        self.next_id += 1
        message = {"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params}
        self.proc.stdin.write(json.dumps(message) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        if not line:
            return {"error": {"message": "server closed stdout"}}
        return json.loads(line)

    def tool(self, tool_name, **args):
        reply = self.call("tools/call", {"name": tool_name, "arguments": args})
        result = reply.get("result", {})
        text = result.get("content", [{}])[0].get("text", "")
        try:
            value = json.loads(text)
        except json.JSONDecodeError:
            value = {"raw": text}
        return {"is_error": result.get("isError", False), "data": value}

    def new(self, name="audit", **args):
        return self.tool("lamynus_new", name=name, **args)

    def open(self, path, **args):
        return self.tool("lamynus_open", path=path, **args)

    def save(self, path=None):
        args = {"path": path} if path is not None else {}
        return self.tool("lamynus_save", **args)

    def command(self, text):
        return self.tool("lamynus_command", text=text)

    def dispatch(self, feature, origin="menu"):
        return self.tool("lamynus_dispatch", feature=feature, origin=origin)

    def point(self, point):
        return self.tool("lamynus_point", point=point)

    def state(self, limit=200):
        return self.tool("lamynus_state", limit=limit)

    def select(self, **args):
        return self.tool("lamynus_select", **args)

    def close(self):
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()
