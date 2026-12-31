# SPDX-License-Identifier: LGPL-2.1-or-later
"""Check equally spaced circular stones in a plane. No Lamynus session or dependencies."""
import argparse
import json
import math


def layout(radius, diameter, gap, arc=360.0, count=None, stations=False):
    if not all(math.isfinite(x) for x in (radius, diameter, gap, arc)):
        raise ValueError("All dimensions must be finite")
    if min(radius, diameter) <= 0 or gap < 0 or not 0 < arc <= 360:
        raise ValueError("Use positive radius and diameter, gap >= 0 and 0 < arc <= 360")
    if count is not None and (type(count) is not int or count < 2):
        raise ValueError("A row requires at least two stones")
    if not math.isfinite(2 * radius) or not math.isfinite(diameter + gap):
        raise ValueError("Dimensions exceed numeric range")

    # The closest pair can be across the unused part of a nearly closed arc.
    closed = arc == 360
    span = diameter + gap
    ratio = span / (2 * radius)
    if ratio < 1e-12:
        raise ValueError("Spacing too small relative to radius for a reliable count")
    minimum_angle = math.degrees(2 * math.asin(min(1, ratio)))
    intervals = arc / minimum_angle
    # Division, asin and degree conversion can each round an exact fit down.
    maximum = math.floor(intervals + 4 * math.ulp(intervals)) + (0 if closed else 1)
    if (ratio > 1 or maximum < 2 or
            (not closed and 360 - arc + 4 * math.ulp(arc) < minimum_angle)):
        maximum = 0

    n = count if count is not None else maximum
    result = dict(max_count=maximum, count=n, fits=2 <= n <= maximum)
    if not n:
        result["reason"] = "No row of at least two stones fits the specified span and end gap"
        return result
    step = arc / (n if closed else n - 1)
    closest = step if closed else min(step, 360 - arc)
    actual_gap = 2 * radius * math.sin(math.radians(closest / 2)) - diameter
    result.update(step_deg=step, minimum_gap_mm=actual_gap)
    if stations:
        if n > 10000:
            raise ValueError("Omit --stations for more than 10000 points")
        result["stations"] = [
            dict(angle_deg=i * step, u_mm=radius * math.cos(math.radians(i * step)),
                 v_mm=radius * math.sin(math.radians(i * step)))
            for i in range(n)
        ]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--radius", type=float, required=True, help="Radius through stone centers (mm)")
    parser.add_argument("--diameter", type=float, required=True, help="Stone diameter (mm)")
    parser.add_argument("--gap", type=float, required=True, help="Required minimum edge clearance (mm)")
    parser.add_argument("--arc", type=float, default=360, help="Degrees from first to last center, 360 for closed")
    parser.add_argument("--count", type=int, help="Test this exact count instead of using the maximum")
    parser.add_argument("--stations", action="store_true", help="Include local coordinates starting at +U")
    try:
        print(json.dumps(layout(**vars(parser.parse_args())), allow_nan=False))
    except (ValueError, OverflowError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
