"""Summarize completed LUMI --soak JSON reports. No access to the desktop."""
from __future__ import annotations

import argparse
import csv
import json
import math
from pathlib import Path

COLUMNS = (
    "scenario", "seconds", "logical_cpus", "dpi", "ticks", "cpu_seconds",
    "interval_cpu_percent_of_machine", "working_set_bytes", "gdi", "user", "handles",
)
SCENARIOS = ("day", "economy", "nap", "panels", "clock")


def number(value: object) -> float:
    if type(value) not in (int, float) or not math.isfinite(value) or value < 0:
        raise ValueError("Expected a nonnegative finite measurement")
    return value


def summarize(path: Path, continuous: bool = False) -> list[list]:
    report = json.loads(path.read_text(encoding="utf-8-sig"))
    if (report["complete"] is not True or report["soak"] is not True
            or report["real_profile"] is not False or report["default_learning"] is not False):
        raise ValueError("Expected a completed isolated, learning-disabled soak report")
    name = report["scenario"]
    cpus, dpi = number(report["logical_cpus"]), number(report["dpi"])
    if name not in SCENARIOS or cpus < 1 or dpi < 1 or len(report["samples"]) < 2:
        raise ValueError("Invalid test environment")
    rows = []
    for s in report["samples"]:
        t, cpu, ticks = map(number, (s["seconds"], s["process_cpu_seconds"], s["ticks"]))
        interval = ""
        if rows:
            prev = rows[-1]
            gap = t - prev[1]
            if gap <= 0 or ticks < prev[4] or cpu < prev[5]:
                raise ValueError("Out-of-order counters")
            # The first timestamp can precede the OS CPU accounting quantum.
            if gap >= 1:
                interval = f"{100 * (cpu - prev[5]) / (gap * cpus):.6f}"
        rows.append([name, t, cpus, dpi, ticks, cpu, interval, number(s["working_set_bytes"]),
                     number(s["gdi"]), number(s["user"]), number(s["handles"])])
    duration = number(report["seconds"])
    if abs(duration - rows[-1][1]) > 2 or duration < 10:
        raise ValueError("Missing final sample")
    peak = max(row[7] for row in rows) / 1048576
    last = number(report["working_set_bytes"]) / 1048576
    avg = number(report["process_cpu_percent_of_machine"])
    longest = max(b[1] - a[1] for a, b in zip(rows, rows[1:]))
    if continuous:
        # Windows can count a suspended machine as elapsed wall time.
        # Check both the OS sampler and how much life was actually simulated.
        # The pet clamps simulation steps to 0.5 s, so a long pause leaves a gap.
        limit = 310. if duration >= 3600 else 25.
        if longest > limit or rows[0][1] > 5.:
            raise ValueError("Missing samples or possible host suspension")
        for a, b in zip(rows, rows[1:]):
            if b[1] - a[1] >= 2. and b[4] <= a[4]:
                raise ValueError("The simulation did not advance between samples")
        # Version 1.0 did not include companion_seconds. Use --continuous
        # only with builds that can supply both independent clocks.
        if "companion_seconds" not in report:
            raise ValueError("Use a 1.1 or newer report for --continuous")
        progressed = number(report["companion_seconds"])
        if abs(progressed - duration) > max(2., duration * .001):
            raise ValueError("Simulation and wall clocks diverged")
        if number(report["renders"]) < duration:
            raise ValueError("Not enough submitted frames for this workload")
        if name == "panels" and report["panel_cycles"] >= 5:
            initial = report["warm_closed_gdi_user_handles"]
            final = report["latest_closed_gdi_user_handles"]
            if not initial or not final or len(initial) != 3 or len(final) != 3:
                raise ValueError("Panel resource samples are missing")
            if any(number(v) > number(u) for u, v in zip(initial, final)):
                raise ValueError("Review the growth in closed-panel resources")
        print(f"  continuity OK, simulated {progressed:.2f} s, "
              f"wall-clock difference {abs(progressed-duration):.3f} s")
    print(f"{name:8} {duration:9.2f}s  CPU {avg:.3f}%  end {last:.2f} MiB  "
          f"sample max {peak:.2f} MiB  {len(rows)} samples  longest gap {longest:.2f}s")
    # Only allow-listed numeric columns and fixed scenario names are exported.
    # Never copy arbitrary JSON, OS paths, process IDs or free-form strings.
    return rows


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path)
    parser.add_argument("--csv", type=Path, help="Optional output file")
    parser.add_argument("--continuous", action="store_true",
                        help="Also check sample gaps, simulation time and closed panel counts (1.1+)")
    args = parser.parse_args()
    rows = [row for path in args.reports for row in summarize(path, args.continuous)]
    if args.csv:
        if args.csv.suffix.lower() != ".csv":
            raise ValueError("Use a .csv output file")
        args.csv.parent.mkdir(parents=True, exist_ok=True)
        with args.csv.open("w", encoding="utf-8", newline="") as fp:
            writer = csv.writer(fp, lineterminator="\n")
            writer.writerow(COLUMNS)
            writer.writerows(rows)


if __name__ == "__main__":
    main()

