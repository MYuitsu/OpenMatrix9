"""Inventory recorded round stones. Geometry and hidden instances require separate checks."""
import argparse
import json
from collections import Counter
from decimal import Decimal
from pathlib import Path

def inventory(value, check_layers=False):
    groups = {}
    colors = {}
    if isinstance(value, dict):
        value = value.get("data", value)
        value = value.get("state", value)
        rows = value["objects"]
        if check_layers:
            colors = {l["name"]: tuple(l["color"][:3]) for l in value.get("layers", [])}
        if value.get("objects_total", len(rows)) != len(rows):
            raise ValueError("Truncated object list. Increase lamynus_state limit.")
    else:
        rows = value
    counts = Counter()
    unknown = []
    for row in rows:
        slot = row.get("extensions", {}).get("lamynus.gem")
        if slot is None:
            if row.get("kind") == "Instance":
                unknown.append(row.get("id"))
            continue
        record = slot.get("payload", slot)
        if isinstance(record, str):
            record = json.loads(record)
        spec = record.get("spec", {})
        shape = spec.get("shape", record.get("cut", ""))
        size = spec.get("width_mm", record.get("diameter_mm"))
        if str(shape).lower() != "round" or not size:
            unknown.append(row.get("id"))
        else:
            counts[Decimal(str(size))] += 1
            if check_layers:
                layer = row.get("layer")
                key = (str(record.get("material", "diamond")).lower(),
                       str(spec.get("cut", "diamond")).lower(), Decimal(str(size)))
                if not layer or groups.setdefault(key, layer) != layer:
                    raise ValueError(f"Missing or inconsistent layer for {key}")
    if check_layers:
        if not groups or unknown:
            raise ValueError("Expected identifiable round gems")
        for key, layer in sorted(groups.items()):
            print(*key, layer, colors.get(layer, "check RGB separately"))
        if len(set(groups.values())) != len(groups):
            raise ValueError("Different gem groups share a layer")
        if colors and len({colors[name] for name in groups.values()}) != len(groups):
            raise ValueError("Different gem groups share a color")
    return counts, unknown

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--expect", nargs="+", metavar="MM=COUNT")
    parser.add_argument("--check-layers", action="store_true")
    args = parser.parse_args()
    data = json.loads(args.source.read_text(encoding="utf-8-sig"))
    counts, unknown = inventory(data, args.check_layers)
    print("Round stones", sum(counts.values()))
    for size, count in sorted(counts.items()):
        print(f"{size} mm x {count}")
    if unknown:
        print("Inspect manually", unknown)
    if args.expect:
        expected = Counter()
        for item in args.expect:
            size, count = item.split("=")
            expected[Decimal(size)] += int(count)
        if expected != counts or unknown:
            raise SystemExit("Inventory differs or requires manual verification")
