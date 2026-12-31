"""Windows disk budget for the checkout used by cargo_logged.py. Preview by default."""
from __future__ import annotations

import argparse
import csv
import ctypes
import os
from pathlib import Path
import re
import stat
import subprocess
import time
from collections import defaultdict

ROOT = Path(__file__).resolve().parents[1]
GIB = 1 << 30
LIMIT = 35 * GIB
KEEP = 2
OLD = 7 * 86400
BINARY = re.compile(r"(\w+)-[0-9a-f]{16}\.exe")
TEST = re.compile(r"((?:crates|addons)/[\w-]+/tests/([\w-]+)(?:/main)?\.rs)(?:\s|$)")
EVIDENCE = (Path("build/logs"), Path("build/standalone-validation/ui-artifacts"))
TEXT_AND_BITMAPS = {".log", ".jsonl", ".json", ".txt", ".csv", ".bmp", ".xml", ".tsv"}
COMPRESSIBLE = (".pdb", ".lib", ".exp", ".rlib", ".rmeta", ".exe")


def redirected(s):
    return stat.S_ISLNK(s.st_mode) or getattr(s, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT


def checked(root, path):
    """Reject junctions anywhere below the checkout, including the final file."""
    current = root
    for part in path.relative_to(root).parts:
        if part == "..":
            raise ValueError(path)
        current = current / part
        if redirected(current.lstat()):
            raise OSError(f"Redirected path: {current}")


def files(root, directory):
    checked(root, directory)
    with os.scandir(directory) as entries:
        for item in entries:
            s = item.stat(follow_symlinks=False)
            if redirected(s):
                continue
            if stat.S_ISDIR(s.st_mode):
                yield from files(root, Path(item.path))
            elif stat.S_ISREG(s.st_mode):
                yield Path(item.path), s


def disk_bytes(path, s):
    if getattr(s, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_COMPRESSED:
        high = ctypes.c_ulong()
        low = ctypes.windll.kernel32.GetCompressedFileSizeW(str(path), ctypes.byref(high))
        if low == -1:
            raise ctypes.WinError()
        return high.value << 32 | (low & 0xFFFFFFFF)
    return s.st_size


def usage(root):
    # Conservative for hard links. Ignore allocation-unit padding on plain files.
    return sum(disk_bytes(p, s) for p, s in files(root, root / "target/debug"))


def stamp(path):
    s = path.lstat()
    if redirected(s) or not stat.S_ISREG(s.st_mode) or s.st_nlink != 1:
        raise OSError(f"Not a private regular file: {path}")
    return s.st_ino, s.st_size, s.st_mtime_ns


def test_sets(root):
    """Use Cargo dep-info to distinguish integration tests from runnable tools."""
    deps = root / "target/debug/deps"
    if not deps.is_dir():
        return {}
    checked(root, deps)
    groups = defaultdict(list)
    for exe in deps.glob("*.exe"):
        match = BINARY.fullmatch(exe.name)
        if not match:
            continue
        dep = exe.with_suffix(".d")
        try:
            stamp(dep)
            with dep.open("rb") as stream:
                line = stream.readline(4096).decode("utf-8").replace("\\", "/")
            lhs, sep, rhs = line.partition(": ")
            if not sep or lhs not in (dep.as_posix(), dep.relative_to(root).as_posix()):
                continue
            src = TEST.match(rhs)
            if not src or src[2].replace("-", "_") != match[1]:
                continue
            checked(root, root / src[1])
            if not (root / src[1]).is_file():
                continue
            bundle = {exe: stamp(exe)}
            for ext in (".pdb", ".lib", ".exp"):
                sibling = exe.with_suffix(ext)
                if sibling.exists():
                    bundle[sibling] = stamp(sibling)
        except (OSError, UnicodeError):
            continue
        groups[src[1]].append(bundle)
    return groups


def stale(groups):
    for versions in groups.values():
        versions.sort(key=lambda b: (max(v[2] for v in b.values()), next(iter(b)).name), reverse=True)
        yield from versions[KEEP:]


def old_evidence(root, now):
    for relative in EVIDENCE:
        folder = root / relative
        if folder.is_dir():
            for path, s in files(root, folder):
                if (path.suffix.lower() in TEXT_AND_BITMAPS and s.st_mtime < now - OLD
                        and s.st_size >= 65536
                        and not getattr(s, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_COMPRESSED
                        # Windows DirEntry.stat() can report zero links for a regular file.
                        and path.lstat().st_nlink == 1):
                    yield path


def running():
    tasklist = Path(os.environ["SystemRoot"]) / "System32/tasklist.exe"
    output = subprocess.check_output([str(tasklist), "/FO", "CSV", "/NH"], timeout=15)
    names = {r[0].lower() for r in csv.reader(output.decode("mbcs", "replace").splitlines())
             if len(r) >= 5 and r[1].isdigit()}
    if not names or names & {"cargo.exe", "rustc.exe"}:
        raise OSError("Cannot confirm Cargo and rustc are idle")
    return names


def prune(root, bundles):
    removed = 0
    for bundle in bundles:
        checked(root, next(iter(bundle)).parent)
        if any(stamp(p) != signature for p, signature in bundle.items()):
            raise OSError("Test changed after preview")
        for path in bundle:
            path.unlink()
            removed += 1
    return removed


def compress(root, paths, need=None):
    # NTFS compression preserves names, file contents and access by old references.
    compact = Path(os.environ["SystemRoot"]) / "System32/compact.exe"
    saved = count = 0
    batch = {}

    def flush():
        nonlocal saved, count
        if not batch:
            return
        active = running()
        for path, signature in batch.items():
            checked(root, path)
            if stamp(path) != signature or path.name.lower() in active:
                raise OSError(f"Busy or changed: {path}")
        subprocess.run([str(compact), "/C", "/Q", *map(str, batch)], check=True,
                       stdout=subprocess.DEVNULL)
        for path, signature in batch.items():
            s = path.stat()
            if s.st_size != signature[1]:
                raise OSError(f"File changed: {path}")
            saved += s.st_size - disk_bytes(path, s)
            count += 1
        batch.clear()

    for path in paths:
        s = path.lstat()
        if redirected(s) or s.st_file_attributes & (stat.FILE_ATTRIBUTE_COMPRESSED |
                stat.FILE_ATTRIBUTE_ENCRYPTED | stat.FILE_ATTRIBUTE_READONLY):
            continue
        if s.st_nlink != 1 or s.st_size < 65536 or len(str(path)) >= 255:
            continue
        batch[path] = stamp(path)
        if len(batch) >= 64 or sum(v[1] for v in batch.values()) >= GIB:
            flush()
            if need is not None and saved >= need:
                break
    flush()
    return count, saved


def maintain(root, apply=False):
    debug = root / "target/debug"
    before = usage(root) if debug.is_dir() else 0
    over = before > LIMIT
    groups = test_sets(root) if over else {}
    old = list(stale(groups))
    old_bytes = sum(disk_bytes(p, p.stat()) for b in old for p in b)
    evidence = list(old_evidence(root, time.time()))
    print(f"debug={before/GIB:.3f} GiB, limit={LIMIT/GIB:g}, keep={KEEP}, "
          f"old test sets={len(old)} ({old_bytes/GIB:.3f} GiB), old evidence candidates={len(evidence)}")
    if not apply:
        for bundle in old:
            print("would remove", ", ".join(p.name for p in bundle))
        return
    if not over and not evidence:
        return
    if os.name != "nt":
        raise OSError("Apply requires Windows process and file checks")
    import msvcrt

    lock = debug / ".cargo-lock"
    checked(root, lock)
    stamp(lock)
    with lock.open("r+b") as handle:
        # Cargo locks this file too. Exit immediately if another maintenance run or build owns it.
        msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        active = running()
        if any(p.name.lower() in active for b in old for p in b):
            raise OSError("An old test is still running")
        # Never prune a previous plan if a rebuild changed the two newest versions.
        if over and list(stale(test_sets(root))) != old:
            raise OSError("Build outputs changed during scan, retry after builds finish")
        removed = prune(root, old)
        after = usage(root) if over else before
        print(f"removed {removed} files; debug={after/GIB:.3f} GiB", flush=True)
        if after > LIMIT:
            deps = debug / "deps"
            checked(root, deps)
            candidates = [p for p in deps.iterdir()
                          if p.suffix in COMPRESSIBLE and re.fullmatch(r"[\w-]+-[0-9a-f]{16}", p.stem)
                          and p.is_file() and p.name.lower() not in active]
            candidates.sort(key=lambda p: (COMPRESSIBLE.index(p.suffix), p.stat().st_mtime))
            count, saved = compress(root, candidates, after - LIMIT + GIB // 2)
            after = usage(root)
            print(f"compressed {count} debug files, saving {saved/GIB:.3f} GiB", flush=True)
        count, saved = compress(root, evidence)
        gain = before - after + saved
        print(f"compressed {count} evidence files, saving {saved/GIB:.3f} GiB; "
              f"debug={after/GIB:.3f} GiB, estimated savings in checkout={gain/GIB:.3f} GiB")
        if after > LIMIT:
            print("Budget exceeded after safe maintenance. The newest two sets remain protected.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="prune stale tests and compress in place")
    try:
        maintain(ROOT, parser.parse_args().apply)
    except (OSError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"Storage maintenance stopped: {exc}\n")
