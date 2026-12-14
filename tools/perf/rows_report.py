#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""A message row's cost, from a run's log (TASK-0515).

Usage: rows_report.py <run log> [<run log> ...]

Reads the `ost_perf` debug lines (RUST_LOG=ost_perf=debug) a run of
`--perf-suite=switches` logged: for each chat switch, "qml: delegates made
for the rows" (the milliseconds the rows took to make, and how many
delegates were made) and "qml: first frame after model" (from then to the
frame that shows them). Prints the cost per delegate (all switches'
milliseconds over all their delegates, and the median switch's) and the
medians of both stages, then the PERF switch and convscroll lines.
"""
import re
import statistics
import sys

ANSI = re.compile(r"\x1b\[[0-9;]*m")
_WHAT = r"(qml: delegates made for the rows|qml: first frame after model \(delegates made\))"
MARK = re.compile(_WHAT + r".*?took_ms=([\d.]+).*?count=(\d+)")
MARK2 = re.compile(r"took_ms=([\d.]+).*?count=(\d+).*?" + _WHAT)


def main():
    made, frame, per = [], [], []
    perf = []
    for path in sys.argv[1:]:
        with open(path, errors="replace") as f:
            for raw in f:
                line = ANSI.sub("", raw)
                m = MARK.search(line)
                if m:
                    stage, took, n = m.group(1), float(m.group(2)), int(m.group(3))
                else:
                    m = MARK2.search(line)
                    if not m:
                        if "PERF switch_p50" in line or "PERF convscroll" in line:
                            perf.append(line.split("PERF ", 1)[1].strip())
                        continue
                    took, n, stage = float(m.group(1)), int(m.group(2)), m.group(3)
                if stage.startswith("qml: delegates"):
                    if n <= 0:
                        continue
                    made.append((took, n))
                    per.append(took / n)
                else:
                    frame.append(took)
    if made:
        total = sum(t for t, _ in made) / sum(n for _, n in made)
        print(f"row sets with delegates: {len(made)}; delegates {sum(n for _, n in made)}")
        print(
            f"ms per delegate: {total:.2f} overall, median switch {statistics.median(per):.2f}, "
            f"p90 {sorted(per)[int(0.9 * (len(per) - 1))]:.2f}"
        )
        print(
            f"rows made (ms): median {statistics.median([t for t, _ in made]):.0f}, "
            f"delegates per set median {statistics.median([n for _, n in made]):.0f}"
        )
    if frame:
        print(f"first frame after the rows (ms): median {statistics.median(frame):.0f}")
    for p in perf:
        print(p)


if __name__ == "__main__":
    main()
