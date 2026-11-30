import importlib.util
from pathlib import Path
import struct
import unittest


spec = importlib.util.spec_from_file_location(
    "gem_guides_inspector", Path(__file__).resolve().parents[1] / "inspect_matrix_gem_guides.py"
)
inspector = importlib.util.module_from_spec(spec)
spec.loader.exec_module(inspector)


def encoded(value):
    raw = (value + "\0").encode("utf-16le")
    return struct.pack("<I", len(raw) // 2) + raw


def record(key, value):
    return inspector.MARKER + encoded(key) + encoded(value)


def fixture():
    return {
        "ProngPointCount": "2", "ProngPoint0": "0.25", "ProngPointLayer0": "1",
        "ProngPoint1": "0.75", "ProngPointLayer1": "2",
        "CPT0": "[1];0,0,0;1,0,0", "CPT1": "[1];0;1",
        "CPT2": "[1];1;1", "CPT3": "1", "CPT4": "[1];0;1",
    }


class GemGuideInspectionTests(unittest.TestCase):
    def test_scans_typed_fields_and_rejects_conflicting_values(self):
        fields = fixture()
        data = b"prefix" + b"".join(record(k, v) for k, v in fields.items())
        self.assertEqual(inspector.check(inspector.candidate_fields(data)), (2, (1, 2)))
        with self.assertRaises(ValueError):
            inspector.candidate_fields(data + record("ProngPointCount", "3"))

    def test_rejects_nonfinite_or_out_of_domain_parameters_and_bad_knots(self):
        for key, value in [("ProngPoint0", "nan"), ("ProngPoint1", "2"),
                           ("CPT1", "[1];1;0"), ("CPT2", "[1];1;0")]:
            fields = fixture()
            fields[key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                inspector.check(fields)


if __name__ == "__main__":
    unittest.main()
