"""Exercises the storage policy only in a disposable checkout."""
import importlib.util
import os
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("lamynus_storage", Path(__file__).resolve().parents[1] / "lamynus_build_storage.py")
storage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(storage)


class StorageTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.deps = self.root / "target/debug/deps"
        self.deps.mkdir(parents=True)
        (self.deps.parent / ".cargo-lock").touch()

    def version(self, index, suite="app/tests/pick.rs"):
        source = self.root / "crates" / suite
        source.parent.mkdir(parents=True, exist_ok=True)
        source.touch()
        exe = self.deps / f"pick-{index:016x}.exe"
        d = exe.with_suffix(".d")
        d.write_text(f"{d}: crates/{suite}\n")
        for path in [exe, exe.with_suffix(".pdb")]:
            path.write_bytes(b"fixture")
            os.utime(path, (1000000000 + index,) * 2)
        return exe

    def old(self):
        return list(storage.stale(storage.test_sets(self.root)))

    def test_wrapper_only_maintains_default_debug_outputs(self):
        wrapper = importlib.util.spec_from_file_location(
            "cargo_logged", Path(__file__).resolve().parents[1] / "cargo_logged.py")
        cargo = importlib.util.module_from_spec(wrapper)
        wrapper.loader.exec_module(cargo)
        with patch.dict(os.environ, {"CARGO_TARGET_DIR": ""}):
            self.assertTrue(cargo.default_debug_run(["build", "-j", "2"]))
            self.assertTrue(cargo.default_debug_run(["test", "--", "--release"]))
            for flags in (["-r"], ["--release"], ["--profile=release"], ["--profile", "custom"],
                          ["--target-dir", "d"], ["--target-dir=d"], ["--target", "another"]):
                self.assertFalse(cargo.default_debug_run(["build", *flags]))
            self.assertFalse(cargo.default_debug_run(["check"]))
            os.environ["CARGO_TARGET_DIR"] = "other"
            self.assertFalse(cargo.default_debug_run(["test"]))

    def test_two_per_source_and_other_outputs_untouched(self):
        a, b, c = [self.version(i) for i in (1, 3, 2)]
        d = self.version(4, "another/tests/pick.rs")
        tool = self.version(5, "app/src/pick.rs")
        outside = self.deps.parent.parent / "release" / a.name
        outside.parent.mkdir()
        outside.touch()
        self.assertEqual(storage.prune(self.root, self.old()), 2)
        self.assertFalse(a.exists())
        self.assertFalse(a.with_suffix(".pdb").exists())
        self.assertTrue(all(p.exists() for p in [b, c, d, tool, outside, a.with_suffix(".d")]))

    def test_hard_link_and_bad_metadata_never_pruned(self):
        a, b, c, _, _ = [self.version(i) for i in range(5)]
        os.link(a, self.root / "other")
        b.with_suffix(".d").write_text("wrong.d: crates/app/tests/pick.rs")
        c.with_suffix(".d").unlink()
        self.assertFalse(self.old())

    def test_changed_file_and_escape_stop_cleanup(self):
        a, _, _ = [self.version(i) for i in range(3)]
        plan = self.old()
        a.with_suffix(".pdb").write_bytes(b"updated symbols")
        with self.assertRaises(OSError):
            storage.prune(self.root, plan)
        self.assertTrue(a.exists())
        with self.assertRaises(ValueError):
            storage.checked(self.root, self.root / "../elsewhere")

    def test_preview_and_under_budget_preserve_every_version(self):
        a, _, _ = [self.version(i) for i in range(3)]
        with patch.object(storage, "LIMIT", 1):
            storage.maintain(self.root)
        if os.name == "nt":
            with patch.object(storage, "running", return_value=set()):
                storage.maintain(self.root, apply=True)
        self.assertTrue(a.exists())

    @unittest.skipUnless(os.name == "nt", "Windows process and Cargo locks")
    def test_busy_build_and_active_test_block_deletion(self):
        a, _, _ = [self.version(i) for i in range(3)]
        with patch.object(storage, "LIMIT", 1):
            for process in ("cargo.exe", "rustc.exe", a.name):
                output = f'"{process}","123","Console","1","1024 K"'
                with patch.object(storage.subprocess, "check_output", return_value=output.encode()):
                    with self.assertRaises(OSError):
                        storage.maintain(self.root, apply=True)
                    self.assertTrue(a.exists())

    def test_only_old_large_evidence_is_eligible(self):
        folder = self.root / "build/logs"
        folder.mkdir(parents=True)
        for name in ("model.lamx", "a.log", "fresh.json", "small.txt"):
            path = folder / name
            path.write_bytes(b"x" * (1 if name.startswith("small") else 65536))
            if not name.startswith("fresh"):
                os.utime(path, (1000000000,) * 2)
        self.assertEqual(list(storage.old_evidence(self.root, time.time())), [folder / "a.log"])

    @unittest.skipUnless(os.name == "nt", "Windows file locking")
    def test_held_cargo_lock_prevents_pruning(self):
        import msvcrt
        a, _, _ = [self.version(i) for i in range(3)]
        with (self.deps.parent / ".cargo-lock").open("r+b") as locked:
            msvcrt.locking(locked.fileno(), msvcrt.LK_NBLCK, 1)
            with patch.object(storage, "LIMIT", 1), patch.object(storage, "running", return_value=set()):
                with self.assertRaises(OSError):
                    storage.maintain(self.root, apply=True)
        self.assertTrue(a.exists())

    def test_skip_linked_evidence(self):
        folder = self.root / "build/logs"
        folder.mkdir(parents=True)
        path = folder / "data.json"
        path.write_bytes(b"x" * 65536)
        os.utime(path, (1000000000,) * 2)
        os.link(path, self.root / "private.json")
        self.assertFalse(list(storage.old_evidence(self.root, time.time())))

    @unittest.skipUnless(os.name == "nt", "Windows compression")
    def test_compact_preserves_bytes(self):
        path = self.root / "test data.jsonl"
        data = b"1234567\n" * 65536
        path.write_bytes(data)
        with patch.object(storage, "running", return_value=set()):
            count, saved = storage.compress(self.root, [path])
        self.assertEqual(count, 1)
        self.assertEqual(path.read_bytes(), data)
        self.assertGreater(saved, 0)


if __name__ == "__main__":
    unittest.main()
