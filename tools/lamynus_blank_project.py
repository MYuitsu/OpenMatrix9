"""Create an empty .lamx project for the OS-mouse acceptance harness."""
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
from lamynus_mcp_client import Client, DEBUG_EXE

if len(sys.argv) != 2:
    raise SystemExit("usage: lamynus_blank_project.py <path.lamx>")
client = Client(DEBUG_EXE)
client.new("gumball os audit")
reply = client.tool("lamynus_save", path=os.path.abspath(sys.argv[1]))
client.close()
if reply["is_error"]:
    raise SystemExit(reply["data"])
print(reply["data"]["saved"])
