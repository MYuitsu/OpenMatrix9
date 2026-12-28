# SPDX-License-Identifier: LGPL-2.1-or-later
"""Independent coordinate checks for the portable jewelry skill helper."""
import math
from pathlib import Path
import runpy
import unittest


layout = runpy.run_path(str(Path(__file__).resolve().parents[2] / "skills" /
                            "openmatrix9-command-selection/scripts/round_layout.py"))["layout"]


class TestRoundLayout(unittest.TestCase):
    def test_full_circle_no_duplicate_and_requested_count(self):
        result = layout(10, 2, 0.2, stations=True)
        self.assertEqual(result["max_count"], 28)
        self.assertAlmostEqual(result["minimum_gap_mm"], 0.239289522066)
        self.assertLess(result["stations"][-1]["angle_deg"], 360)
        too_many = layout(10, 2, 0.2, count=29)
        self.assertFalse(too_many["fits"])
        self.assertEqual(too_many["count"], 29)
        self.assertLess(too_many["minimum_gap_mm"], 0.2)

    def test_open_arc_includes_both_ends(self):
        result = layout(10, 2, 0.2, arc=120, stations=True)
        self.assertEqual(result["max_count"], 10)
        self.assertAlmostEqual(result["stations"][-1]["angle_deg"], 120)
        self.assertAlmostEqual(result["stations"][-1]["u_mm"], -5)

    def test_narrow_gap_across_opening(self):
        self.assertEqual(layout(10, 2, 0, arc=355)["max_count"], 0)
        result = layout(10, 2, 0, arc=355, count=3)
        self.assertFalse(result["fits"])
        self.assertLess(result["minimum_gap_mm"], 0)

    def test_exact_fit(self):
        for count in range(2, 501):
            diameter = 20 * math.sin(math.pi / count)
            self.assertEqual(layout(10, diameter, 0)["max_count"], count)
        self.assertEqual(layout(1, 3, 0)["max_count"], 0)

    def test_all_pairs_and_maximality(self):
        for arc in (30, 120, 180, 215, 320, 345, 360):
            for diameter in (1.4, 2.8, 4.2):
                maximum = layout(10, diameter, 0.2, arc)["max_count"]
                for n in {max(2, maximum), max(2, maximum + 1)}:
                    row = layout(10, diameter, 0.2, arc, n, stations=True)
                    pts = [(s["u_mm"], s["v_mm"]) for s in row["stations"]]
                    gap = min(math.dist(p, q) for i, p in enumerate(pts) for q in pts[:i]) - diameter
                    self.assertAlmostEqual(gap, row["minimum_gap_mm"])
                    self.assertEqual(gap >= 0.2, n == maximum)

    def test_invalid_inputs(self):
        for args in [(0, 1, 0), (1, -1, 0), (1, 1, -1), (1, 1, 0, 361),
                     (1, math.nan, 0), (math.inf, 1, 1), (2, 1, 0, 300, 1)]:
            with self.assertRaises(ValueError):
                layout(*args)


if __name__ == "__main__":
    unittest.main()
