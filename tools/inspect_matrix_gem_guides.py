#!/usr/bin/env python3
"""Summarize MatrixICGem guide metadata from a local Matrix library.

This is a diagnostic scanner, not a 3DM importer: it does not validate archive
chunks or object ownership. Do not use its output to construct production gems.
No asset geometry or parameter values are copied into the source tree.
"""
import argparse
from collections import Counter
import math
from pathlib import Path
import struct


MARKER = struct.pack("<II", 3, 12) + "MatrixICGem\0".encode("utf-16le")


def read_string(data, offset):
    if offset + 4 > len(data):
        raise ValueError("truncated string length")
    count = struct.unpack_from("<I", data, offset)[0]
    end = offset + 4 + count * 2
    if not 1 <= count <= 100_000 or end > len(data):
        raise ValueError("invalid string length")
    raw = data[offset + 4:end].decode("utf-16le")
    if not raw.endswith("\0") or "\0" in raw[:-1]:
        raise ValueError("invalid string terminator")
    return raw[:-1], end


def candidate_fields(data):
    fields = {}
    pos = 0
    while (pos := data.find(MARKER, pos)) >= 0:
        try:
            key, end = read_string(data, pos + len(MARKER))
            value, _ = read_string(data, end)
        except (ValueError, UnicodeDecodeError):
            pos += len(MARKER)
            continue
        if key in fields and fields[key] != value:
            raise ValueError("conflicting metadata keys")
        fields[key] = value
        pos += len(MARKER)
    return fields


def numeric_array(text):
    parts = text.split(";")
    if not parts[0].startswith("[") or not parts[0].endswith("]"):
        raise ValueError("invalid array header")
    if int(parts[0][1:-1]) + 1 != len(parts) - 1:
        raise ValueError("array length mismatch")
    values = [float(value) for value in parts[1:]]
    if not all(math.isfinite(value) for value in values):
        raise ValueError("non-finite array value")
    return values


def check(fields):
    count = int(fields["ProngPointCount"])
    if not 0 <= count <= 1000:
        raise ValueError("invalid prong count")
    domain = numeric_array(fields["CPT4"])
    if len(domain) != 2 or domain[0] >= domain[1]:
        raise ValueError("invalid curve domain")
    knots = numeric_array(fields["CPT1"])
    weights = numeric_array(fields["CPT2"])
    degree = int(fields["CPT3"])
    if not 1 <= degree < len(weights) or len(knots) != len(weights) + degree - 1:
        raise ValueError("invalid curve degree or knot count")
    if any(weight <= 0 for weight in weights) or any(a > b for a, b in zip(knots, knots[1:])):
        raise ValueError("invalid curve weights or knot order")
    points = fields["CPT0"].split(";")
    if not points[0].startswith("[") or int(points[0][1:-1]) + 1 != len(weights) or len(points) - 1 != len(weights):
        raise ValueError("invalid control points")
    for point in points[1:]:
        coords = [float(value) for value in point.split(",")]
        if len(coords) != 3 or not all(math.isfinite(value) for value in coords):
            raise ValueError("invalid control point")
    groups = set()
    for i in range(count):
        param = float(fields[f"ProngPoint{i}"])
        group = int(fields[f"ProngPointLayer{i}"])
        if not math.isfinite(param) or not domain[0] - 1e-7 <= param <= domain[1] + 1e-7:
            raise ValueError("prong parameter outside curve domain")
        groups.add(group)
    return count, tuple(sorted(groups))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("library", type=Path)
    args = parser.parse_args()
    files = sorted(args.library.rglob("*.3dm"))
    counts, groups, errors = Counter(), Counter(), []
    for file in files:
        try:
            count, group = check(candidate_fields(file.read_bytes()))
            counts[count] += 1
            groups[group] += 1
        except (KeyError, ValueError, OSError, struct.error) as error:
            errors.append((str(file.relative_to(args.library)), str(error)))
    print(f"files={len(files)} valid={sum(counts.values())} errors={len(errors)}")
    print(f"prong_count_distribution={dict(sorted(counts.items()))}")
    print(f"group_distributions={dict(sorted(groups.items()))}")
    for path, error in errors:
        print(f"{path}: {error}")
    return int(not files or bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
