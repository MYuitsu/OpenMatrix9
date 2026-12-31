"""Check the actual Lamynus native command table before packaging a Windows DLL.

This intentionally loads trusted, locally built code. It does not change a profile.
"""
import argparse
import ctypes
import hashlib
import json
from pathlib import Path
import tomllib


class LamynusStr(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("length", ctypes.c_size_t)]


def verify(dll, manifest, catalog):
    spec = tomllib.loads(manifest.read_text(encoding="utf-8-sig"))
    library = ctypes.CDLL(str(dll.resolve()))
    library.lamynus_addon_abi_version.restype = ctypes.c_uint32
    if library.lamynus_addon_abi_version() != 1:
        raise ValueError("unsupported Lamynus add-on ABI")
    library.lamynus_addon_command_count.restype = ctypes.c_size_t
    count = library.lamynus_addon_command_count()
    if not 0 < count <= 4096:
        raise ValueError(f"invalid command count: {count}")
    library.lamynus_addon_command_name.argtypes = [ctypes.c_size_t]
    library.lamynus_addon_command_name.restype = LamynusStr
    names = []
    for index in range(count):
        value = library.lamynus_addon_command_name(index)
        if not value.data or not 0 < value.length <= 512:
            raise ValueError(f"invalid command name at {index}")
        names.append(ctypes.string_at(value.data, value.length).decode("utf-8"))
    expected = {command["id"] for command in spec["commands"]}
    tools = set()
    if spec["id"] == "lamynus_matrix":
        layout = json.loads(catalog.read_text(encoding="utf-8-sig"))
        tools = set(next(menu["commands"] for menu in layout["menus"] if menu["name"] == "Tools"))
    actual = set(names)
    with dll.open("rb") as source:
        fingerprint = hashlib.file_digest(source, "sha256").hexdigest()
    result = {
        "dll": str(dll.resolve()), "sha256": fingerprint,
        "exported_commands": count, "manifest_commands": len(expected),
        "tools_commands": len(tools), "registered_tools": len(tools & actual),
        "missing_commands": sorted(expected - actual),
        "missing_tools": sorted(tools - actual),
        "duplicate_exports": len(names) != len(actual),
    }
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return not (result["missing_commands"] or result["missing_tools"] or result["duplicate_exports"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dll", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--catalog", type=Path, default=Path("Resources/menu/layout.json"))
    args = parser.parse_args()
    try:
        raise SystemExit(0 if verify(args.dll, args.manifest, args.catalog) else 1)
    except (OSError, ValueError, AttributeError, KeyError) as error:
        parser.exit(1, f"Native add-on verification failed: {error}\n")
