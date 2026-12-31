"""Read an Lamynus state snapshot and check explicit geometry requirements."""
import argparse
import json
import sys
from collections import Counter
from pathlib import Path


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def snapshot(data):
    state = data.get("data", data)
    state = state.get("state", state)
    rows = state["objects"]
    if not rows or state.get("objects_truncated") or state["objects_total"] != len(rows):
        raise ValueError("Empty or incomplete state. Increase lamynus_state limit.")
    objects = {o["id"]: o for o in rows}
    if len(objects) != len(rows) or not all(objects):
        raise ValueError("Missing or duplicate object IDs")
    return state, objects


def check(args):
    state, objects = snapshot(read(args.state))
    errors = []
    curves, gems = set(), set()
    layers = {layer["name"] for layer in state.get("layers", [])}
    counts = Counter()
    for key, obj in objects.items():
        kind = obj["kind"].lower()
        layer = obj.get("layer")
        counts[obj["kind"], layer] += 1
        if args.no_mesh and kind not in {"curve", "surface", "brep", "nativebrep", "point"}:
            errors.append(f"{key} {obj['kind']} violates the check or needs inspection")
        if kind == "curve":
            curves.add(key)
            if args.curve_layer and layer != args.curve_layer:
                errors.append(f"{key} curve on {layer}")
        elif args.curves_only or (args.curve_layer and layer == args.curve_layer):
            errors.append(f"{key} unexpected {kind} on {layer}")
        if "lamynus.gem" in obj.get("extensions", {}):
            gems.add(key)
            if args.gem_brep and kind not in {"brep", "nativebrep"}:
                errors.append(f"{key} gem is {kind}")
    if args.curve_layer and (not curves or args.curve_layer not in layers):
        errors.append("Missing construction curves or layer")
    if args.gem_brep and not gems:
        errors.append("No marked gems")
    if args.keep_curve_ids:
        ref = read(args.keep_curve_ids)
        if isinstance(ref, list):
            required = set(ref)
        else:
            previous, old = snapshot(ref)
            if previous["document"]["id"] != state["document"]["id"]:
                raise ValueError("Different document IDs")
            required = {key for key, obj in old.items() if obj["kind"].lower() == "curve"}
        if not required:
            raise ValueError("No reference curve IDs")
        if required - curves:
            errors.append(f"Lost {len(required - curves)} curve IDs: {sorted(required-curves)[:5]}")
    print(f"Objects {len(objects)}, curves {len(curves)}, marked gems {len(gems)}")
    for (kind, layer), count in counts.items():
        print(kind, layer, count)
    if errors:
        raise ValueError(f"{len(errors)} issues. " + " | ".join(errors[:5]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("state", type=Path)
    parser.add_argument("--no-mesh", action="store_true")
    parser.add_argument("--curves-only", action="store_true")
    parser.add_argument("--curve-layer")
    parser.add_argument("--keep-curve-ids", type=Path)
    parser.add_argument("--gem-brep", action="store_true")
    try:
        check(parser.parse_args())
    except (KeyError, TypeError, AttributeError, ValueError, OSError) as exc:
        sys.exit(f"FAIL: {exc}")
