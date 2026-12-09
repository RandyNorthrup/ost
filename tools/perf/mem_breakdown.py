#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""OST's memory, process by process (TASK-0492).

Usage: mem_breakdown.py <pid of ost-desktop> [--maps N] [--json]

For ost-desktop and every process under it (QtWebEngineProcess: zygotes,
renderers, the GPU and utility processes), from /proc/<pid>/smaps_rollup:
RSS, PSS, shared and private pages, anonymous memory and swap, in MB.
With --maps N, ost-desktop's N largest mappings by PSS (its [heap], the
anonymous regions, the libraries) follow.

The like-for-like numbers against Windows' counters for Teams:
- "private" (Private_Clean + Private_Dirty, resident) is closest to a
  Windows process's private working set;
- "anon" + "swap" (anonymous memory, resident or swapped) is the private
  memory it has touched. Windows' private bytes also count committed pages
  never touched: tools/perf/ost_bench.py's `committed` counts them (the
  accountable mappings, VmFlags `ac`, plus touched MAP_NORESERVE pages).
"""
import json
import os
import sys

FIELDS = ("Rss", "Pss", "Shared_Clean", "Shared_Dirty", "Private_Clean", "Private_Dirty", "Anonymous", "Swap")


def children(pid):
    out = []
    try:
        for t in os.listdir(f"/proc/{pid}/task"):
            with open(f"/proc/{pid}/task/{t}/children") as f:
                out += [int(x) for x in f.read().split()]
    except OSError:
        pass
    return out


def tree(pid):
    seen, todo = [], [pid]
    while todo:
        p = todo.pop()
        seen.append(p)
        todo += children(p)
    return seen


def rollup(pid):
    r = dict.fromkeys(FIELDS, 0)
    with open(f"/proc/{pid}/smaps_rollup") as f:
        for line in f:
            k, _, rest = line.partition(":")
            if k in r:
                r[k] = int(rest.split()[0]) / 1024
    return r


def kind(pid):
    try:
        with open(f"/proc/{pid}/cmdline", "rb") as f:
            argv = f.read().split(b"\0")
    except OSError:
        return "?"
    name = os.path.basename(argv[0].decode(errors="replace"))
    t = next((a.decode()[7:] for a in argv if a.startswith(b"--type=")), "")
    sub = next((a.decode()[18:] for a in argv if a.startswith(b"--utility-sub-type=")), "")
    return f"{name} {t} {sub}".strip()


def maps(pid, n):
    regions, cur = [], None
    with open(f"/proc/{pid}/smaps") as f:
        for line in f:
            parts = line.split()
            if not parts:
                continue
            if "-" in parts[0] and not parts[0].endswith(":"):
                cur = {"name": parts[5] if len(parts) > 5 else "[anon]", "Pss": 0, "Anonymous": 0}
                regions.append(cur)
            elif parts[0] in ("Pss:", "Anonymous:") and cur is not None:
                cur[parts[0][:-1]] += int(parts[1]) / 1024
    by = {}
    for r in regions:
        b = by.setdefault(r["name"], {"Pss": 0, "Anonymous": 0, "n": 0})
        b["Pss"] += r["Pss"]
        b["Anonymous"] += r["Anonymous"]
        b["n"] += 1
    return sorted(by.items(), key=lambda kv: -kv[1]["Pss"])[:n]


def main():
    pid = int(sys.argv[1])
    nmaps = int(sys.argv[sys.argv.index("--maps") + 1]) if "--maps" in sys.argv else 0
    rows = []
    for p in tree(pid):
        try:
            rows.append({"pid": p, "kind": kind(p), **rollup(p)})
        except OSError:
            pass
    total = {k: sum(r[k] for r in rows) for k in FIELDS}
    if "--json" in sys.argv:
        print(json.dumps({"rows": rows, "total": total}))
        return
    print(f"{'pid':>7} {'kind':<44} {'rss':>7} {'pss':>7} {'shared':>7} {'private':>7} {'anon':>7} {'swap':>6}")
    for r in rows + [{"pid": "", "kind": "total", **total}]:
        shared = r["Shared_Clean"] + r["Shared_Dirty"]
        private = r["Private_Clean"] + r["Private_Dirty"]
        print(
            f"{r['pid']:>7} {r['kind'][:44]:<44} {r['Rss']:7.1f} {r['Pss']:7.1f} "
            f"{shared:7.1f} {private:7.1f} {r['Anonymous']:7.1f} {r['Swap']:6.1f}"
        )
    if nmaps:
        print("\nost-desktop's largest mappings by PSS (MB):")
        for name, b in maps(pid, nmaps):
            print(f"{b['Pss']:8.1f} pss {b['Anonymous']:8.1f} anon {b['n']:4d}x  {name}")


if __name__ == "__main__":
    main()
