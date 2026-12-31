#!/usr/bin/env python3
"""Measure Lamynus Sculpt input-to-display on Windows using Intel PresentMon.

Build Lamynus Release with test-fixtures. The fixture replays pointer events in
the native window. ETW tracks only that process. Missing frames remain missing.
"""
import argparse
import bisect
import csv
import ctypes
from ctypes import wintypes
import json
import math
import os
from pathlib import Path
import subprocess
import threading
import time


def qpc_clock():
    """Translate Windows performance counter ticks into Unix microseconds."""
    perf = ctypes.windll.kernel32
    frequency = ctypes.c_longlong()
    counter = ctypes.c_longlong()
    if not perf.QueryPerformanceFrequency(ctypes.byref(frequency)):
        raise OSError("QueryPerformanceFrequency failed")
    left = time.time_ns()
    if not perf.QueryPerformanceCounter(ctypes.byref(counter)):
        raise OSError("QueryPerformanceCounter failed")
    right = time.time_ns()
    us_per_tick = 1_000_000 / frequency.value
    origin = (left + right) / 2000 - counter.value * us_per_tick
    return origin, us_per_tick


def pace_events(draws, ack, hold_ms, stop):
    """Allow the native fixture's next event after a revision has had time to present."""
    published = None
    with draws.open() as stream:
        while not stop.wait(0.002):
            line = stream.readline()
            if line:
                revision, timestamp = line.strip().split(",")
                published = int(revision), int(timestamp)
            elif published and time.time_ns() // 1000 >= published[1] + hold_ms * 1000:
                ack.write_text(str(published[0]))
                published = None


def acknowledge_display(output, trace, draws, ack, origin, us_per_tick):
    """Advance the fixture only after ETW confirms a displayed Present for the current texture."""
    with trace.open("w", newline="") as sink, draws.open() as paint:
        reader = csv.DictReader(output)
        writer = csv.DictWriter(sink, fieldnames=reader.fieldnames)
        writer.writeheader()
        current = None
        acknowledged = None
        for row in reader:
            writer.writerow(row)
            for line in paint:
                rev, stamp = line.strip().split(",")
                current = int(rev), int(stamp)
            if current is None or current[0] == acknowledged or row.get("Dropped") != "0":
                continue
            delay = row.get("msUntilDisplayed", row.get("MsUntilDisplayed"))
            if delay and delay != "NA" and float(delay) > 0:
                present_us = origin + int(row["QPCTime"]) * us_per_tick
                if present_us >= current[1]:
                    acknowledged = current[0]
                    ack.write_text(str(acknowledged))


def click_benchmark_window(user, window, owner, pid):
    """Click only an exposed point verified to belong to the disposable Lamynus window."""
    user.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int,
                                  ctypes.c_int, ctypes.c_int, wintypes.UINT]
    user.WindowFromPoint.argtypes = [wintypes.POINT]
    user.WindowFromPoint.restype = wintypes.HWND
    user.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    flags = 0x0001 | 0x0002 | 0x0010  # preserve size, location and activation
    if not user.SetWindowPos(window, -1, 0, 0, 0, 0, flags):
        return False
    initial = wintypes.POINT()
    user.GetCursorPos(ctypes.byref(initial))
    rect = wintypes.RECT()
    user.GetClientRect(window, ctypes.byref(rect))
    point = wintypes.POINT()
    try:
        for x in (12, rect.right // 2, rect.right // 4):
            point = wintypes.POINT(x, 12)
            if user.ClientToScreen(window, ctypes.byref(point)) and owner(user.WindowFromPoint(point)) == pid:
                break
        else:
            return False
        if not user.SetCursorPos(point.x, point.y):
            return False
        if owner(user.WindowFromPoint(point)) != pid:
            return False
        user.mouse_event(0x0002, 0, 0, 0, 0)
        user.mouse_event(0x0004, 0, 0, 0, 0)
        return True
    finally:
        position = wintypes.POINT()
        if user.GetCursorPos(ctypes.byref(position)) and (position.x, position.y) == (point.x, point.y):
            user.SetCursorPos(initial.x, initial.y)
        user.SetWindowPos(window, -2, 0, 0, 0, 0, flags)


def record_memory(process, path, stop, foreground=False, click_focus=False):
    """Keep the OS lifetime peak for the benchmark process, including startup and Undo."""
    class Counters(ctypes.Structure):
        _fields_ = [("size", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
            (name, ctypes.c_size_t) for name in (
                "peak_ws", "ws", "peak_paged", "paged", "peak_nonpaged",
                "nonpaged", "commit", "peak_commit")
        ]

    get_info = ctypes.windll.psapi.GetProcessMemoryInfo
    get_info.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
    user = ctypes.windll.user32
    user.GetForegroundWindow.restype = wintypes.HWND
    user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user.SetForegroundWindow.argtypes = [wintypes.HWND]
    user.IsWindowVisible.argtypes = [wintypes.HWND]
    user.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    def owner(window):
        pid = wintypes.DWORD()
        user.GetWindowThreadProcessId(window, ctypes.byref(pid))
        return pid.value

    previous = user.GetForegroundWindow()
    attempted = False
    first_draw = path.with_suffix("").with_suffix(".draw.csv")
    def activate_own_window():
        nonlocal attempted
        @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
        def visit(window, _):
            nonlocal attempted
            if owner(window) == process.pid and user.IsWindowVisible(window):
                rect = wintypes.RECT()
                user.GetClientRect(window, ctypes.byref(rect))
                if rect.right > 500 and rect.bottom > 400:
                    user.SetForegroundWindow(window)
                    if owner(user.GetForegroundWindow()) != process.pid:
                        # Switch once to the same disposable window, then observe.
                        # User interaction after the initial request takes precedence.
                        user.SwitchToThisWindow.argtypes = [wintypes.HWND, wintypes.BOOL]
                        user.SwitchToThisWindow.restype = None
                        user.SwitchToThisWindow(window, True)
                    if click_focus and owner(user.GetForegroundWindow()) != process.pid:
                        peaks["clicked_owned_window"] = click_benchmark_window(user, window, owner, process.pid)
                    attempted = True
                    return False
            return True
        user.EnumWindows(visit, 0)

    counters = Counters()
    counters.size = ctypes.sizeof(counters)
    peaks = {"peak_working_set_bytes": 0, "peak_commit_bytes": 0, "samples": 0,
             "foreground_samples": 0, "foreground_requested": foreground}
    focus_trace = []
    while not stop.is_set() and process.poll() is None:
        if get_info(int(process._handle), ctypes.byref(counters), counters.size):
            peaks["peak_working_set_bytes"] = max(peaks["peak_working_set_bytes"], counters.peak_ws)
            peaks["peak_commit_bytes"] = max(peaks["peak_commit_bytes"], counters.peak_commit)
            peaks["samples"] += 1
            has_focus = owner(user.GetForegroundWindow()) == process.pid
            if foreground:
                focus_trace.append((time.time_ns() // 1000, has_focus))
            if has_focus:
                peaks["foreground_samples"] += 1
            elif foreground and not attempted and first_draw.exists() and first_draw.stat().st_size:
                activate_own_window()
        stop.wait(0.05 if foreground else 0.25)
    event_file = path.with_suffix("").with_suffix(".input.csv")
    if foreground and event_file.exists():
        focused = {str(i): 0 for i in range(1, 4)}
        focus_file = path.with_suffix("").with_suffix(".focus.csv")
        with event_file.open(newline="") as stream, focus_file.open("w", newline="") as output:
            writer = csv.writer(output)
            writer.writerow(["trial", "phase", "revision", "foreground_on_both_sides"])
            for trial, phase, revision, stamp in csv.reader(stream):
                i = bisect.bisect_left(focus_trace, (int(stamp), False))
                has_neighbors = 0 < i < len(focus_trace)
                is_focused = has_neighbors and focus_trace[i-1][1] and focus_trace[i][1]
                writer.writerow([trial, phase, revision, int(is_focused) if has_neighbors else ""])
                if is_focused:
                    focused[phase] += 1
        peaks["events_bracketed_by_foreground_samples"] = focused
    if foreground and previous and owner(user.GetForegroundWindow()) == process.pid:
        user.SetForegroundWindow(previous)
    path.write_text(json.dumps(peaks) + "\n", encoding="utf-8")


def capture(args, env, trace, origin, us_per_tick):
    stop = threading.Event()
    pacer = None
    if args.hold_ms or args.await_display:
        draws = Path(env["LAMYNUS_SCULPT_ETW_LOG"])
        ack = args.csv.with_suffix(".ack")
        draws.touch()
        ack.write_text("")
        env["LAMYNUS_SCULPT_SCREEN"] = str(ack)
        if args.hold_ms:
            pacer = threading.Thread(target=pace_events, args=(draws, ack, args.hold_ms, stop), daemon=True)
            pacer.start()
    with args.csv.with_suffix(".native.log").open("w") as native, args.csv.with_suffix(".etw.log").open("w") as messages:
        app = subprocess.Popen([args.binary, "--ui", args.fixture], env=env,
                               stdout=native, stderr=subprocess.STDOUT)
        memory = threading.Thread(target=record_memory,
            args=(app, args.csv.with_suffix(".memory.json"), stop,
                  args.foreground or args.click_focus, args.click_focus), daemon=True)
        memory.start()
        session = f"LamynusSculpt{app.pid}"
        try:
            destination = ["--output_stdout"] if args.await_display else ["--output_file", trace]
            trace_process = subprocess.Popen([
                args.presentmon, "--process_id", str(app.pid), "--session_name", session,
                "--v1_metrics", "--qpc_time", "--no_track_input", "--no_track_gpu",
                "--no_console_stats", "--terminate_on_proc_exit", *destination,
            ], stdout=subprocess.PIPE if args.await_display else messages, stderr=messages, text=True)
            reader = None
            if args.await_display:
                reader = threading.Thread(target=acknowledge_display,
                    args=(trace_process.stdout, trace, draws, ack, origin, us_per_tick), daemon=True)
                reader.start()
            try:
                return_code = app.wait(timeout=max(120, args.trials * 30))
            finally:
                try:
                    trace_process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    subprocess.run([args.presentmon, "--session_name", session,
                                    "--terminate_existing_session"], stdout=messages,
                                   stderr=subprocess.STDOUT, timeout=10, check=False)
                    trace_process.wait(timeout=10)
                if reader:
                    reader.join(timeout=10)
            if return_code:
                raise RuntimeError(f"Lamynus exited with code {return_code}")
        finally:
            stop.set()
            memory.join(timeout=2)
            if pacer is not None:
                pacer.join(timeout=2)
            if app.poll() is None:
                app.terminate()
                app.wait()


def displayed_revisions(trace, draw_log, origin, us_per_tick):
    """Pair each changed viewport texture with the first displayed Present in its interval."""
    frames = []
    with trace.open(encoding="utf-8-sig", newline="") as stream:
        for row in csv.DictReader(stream):
            delay = row.get("msUntilDisplayed", row.get("MsUntilDisplayed"))
            if row["Dropped"] != "0" or delay in (None, "", "NA") or float(delay) <= 0:
                continue
            present = origin + int(row["QPCTime"]) * us_per_tick
            frames.append((present, present + float(delay) * 1000))
    frames.sort()
    with draw_log.open(newline="") as stream:
        draws = [(int(r), int(ts)) for r, ts in csv.reader(stream)]
    seen = {}
    for i, (revision, begin) in enumerate(draws):
        end = draws[i + 1][1] if i + 1 < len(draws) else math.inf
        p = bisect.bisect_left(frames, (begin, -math.inf))
        if p < len(frames) and frames[p][0] < end:
            seen[revision] = frames[p][1]
    return seen


def report(args, seen, draws):
    samples = {1: [], 2: [], 3: []}
    first_samples = {1: [], 2: [], 3: []}
    with draws.open(newline="") as draw_stream:
        timeline = [(int(stamp), int(revision)) for revision, stamp in csv.reader(draw_stream)]
    with args.csv.with_suffix(".input.csv").open(newline="") as events, args.csv.with_suffix(".screen.csv").open("w", newline="") as result, args.csv.with_suffix(".first-screen.csv").open("w", newline="") as first:
        writer = csv.writer(result)
        writer.writerow(["trial", "phase", "revision", "input_us", "observed_us", "latency_ms"])
        first_writer = csv.writer(first)
        first_writer.writerow(["trial", "phase", "revision", "displayed_revision", "input_us", "observed_us", "latency_ms"])
        for trial, phase, revision, start in csv.reader(events):
            end_revision, start_us = int(revision), int(start)
            observed = seen.get(end_revision)
            # A Dyntopo move paints the deformation immediately, then may paint an exact
            # remesh while the event stays down. Measure the first displayed deformation
            # as well as the settled revision. Release still requires the committed mesh.
            first_seen = None if observed is None else (observed, end_revision)
            if phase in ("1", "2"):
                index = bisect.bisect_left(timeline, (start_us, -1))
                while index < len(timeline):
                    _, candidate = timeline[index]
                    if candidate > end_revision:
                        break
                    if candidate in seen:
                        pair = seen[candidate], candidate
                        if first_seen is None or pair < first_seen:
                            first_seen = pair
                    index += 1
            if first_seen is not None:
                stamp, displayed = first_seen
                latency = (stamp - start_us) / 1000
                if latency < 0:
                    raise RuntimeError("display clock precedes input")
                first_writer.writerow([trial, phase, revision, displayed, start, stamp, latency])
                first_samples[int(phase)].append(latency)
            if observed is None:
                continue
            milliseconds = (observed - int(start)) / 1000
            if milliseconds < 0:
                raise RuntimeError("clock moved backwards")
            writer.writerow([trial, phase, revision, start, observed, milliseconds])
            samples[int(phase)].append(milliseconds)
    for phase, values in samples.items():
        if values:
            p95 = sorted(values)[math.ceil(0.95 * len(values)) - 1]
            print(f"phase {phase}: n={len(values)}/{args.trials}, p95={p95:.3f} ms")
    for phase, values in first_samples.items():
        if values:
            p95 = sorted(values)[math.ceil(0.95 * len(values)) - 1]
            print(f"first visible phase {phase}: n={len(values)}/{args.trials}, p95={p95:.3f} ms")
    if any(len(values) != args.trials for values in samples.values()):
        raise SystemExit("incomplete desktop capture; see the per-phase sample counts")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("csv", type=Path)
    parser.add_argument("--presentmon", required=True, type=Path, help="PresentMon console executable")
    parser.add_argument("--trials", type=int, default=100)
    pace = parser.add_mutually_exclusive_group()
    pace.add_argument("--hold-ms", type=int, default=0,
                        help="Hold each revision before injecting the next event. Only ETW latency excludes this dwell.")
    pace.add_argument("--await-display", action="store_true",
                      help="Wait for a non-dropped ETW present before injecting the next input phase.")
    parser.add_argument("--brush", default="Brush")
    parser.add_argument("--axes", default="X")
    parser.add_argument("--dynamic", action="store_true")
    parser.add_argument("--million", action="store_true")
    parser.add_argument("--input-mesh", action="store_true",
                        help="Benchmark the editable mesh and saved Sculpt levels in the supplied Lamynus fixture")
    parser.add_argument("--foreground", action="store_true",
                        help="Ask Windows to foreground the benchmark window, and record how often it had focus")
    parser.add_argument("--click-focus", action="store_true",
                        help="Temporarily raise the fixture window and click its verified visible header to activate it")
    args = parser.parse_args()
    if args.trials < 1:
        parser.error("--trials must be positive")
    args.binary, args.fixture, args.csv = (p.resolve() for p in (args.binary, args.fixture, args.csv))
    args.csv.parent.mkdir(parents=True, exist_ok=True)
    trace = args.csv.with_suffix(".present.csv")
    draws = args.csv.with_suffix(".draw.csv")
    if any(p.exists() for p in (args.csv, trace, draws)):
        parser.error(f"measurement already exists: {args.csv}")
    env = dict(os.environ, LAMYNUS_SCULPT_BENCH=str(args.csv), LAMYNUS_SCULPT_ETW_LOG=str(draws),
               LAMYNUS_SCULPT_TRIALS=str(args.trials), LAMYNUS_SCULPT_BRUSH=args.brush,
               LAMYNUS_SCULPT_AXES=args.axes)
    for name, enabled in (("LAMYNUS_SCULPT_DYNAMIC", args.dynamic), ("LAMYNUS_SCULPT_MILLION", args.million),
                          ("LAMYNUS_SCULPT_INPUT_MESH", args.input_mesh)):
        if enabled:
            env[name] = "1"
        else:
            env.pop(name, None)
    env.pop("LAMYNUS_SCULPT_SCREEN", None)
    origin, us_per_tick = qpc_clock()
    args.csv.with_suffix(".clock.json").write_text(json.dumps(
        {"unix_us_origin": origin, "us_per_qpc_tick": us_per_tick}) + "\n", encoding="utf-8")
    capture(args, env, trace, origin, us_per_tick)
    with args.csv.open() as stream:
        for line in stream:
            if line.startswith("refused during preparation:"):
                raise SystemExit(line.strip())
    if not draws.is_file() or not trace.is_file():
        raise SystemExit("No matching viewport or Windows display trace was produced")
    report(args, displayed_revisions(trace, draws, origin, us_per_tick), draws)


if __name__ == "__main__":
    main()
