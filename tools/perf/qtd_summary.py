#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Where a qmlprofiler trace spends the GUI thread (TASK-0515).

Usage: qtd_summary.py <trace.qtd> [--file Conversation.qml] [--lines A-B] [--top N]

Prints the QML events (object creation, bindings, JavaScript, signal
handlers) by self time (their time minus the events inside them), with
their inclusive time and count. --file and --lines keep the events from
one file (and a line range, e.g. a delegate's).
"""
import sys
import xml.etree.ElementTree as ET
from collections import defaultdict

KINDS = {
    "Compiling": "compile",
    "Creating": "create",
    "Binding": "binding",
    "HandlingSignal": "signal",
    "Javascript": "js",
}


def main():
    path = sys.argv[1]
    want_file = sys.argv[sys.argv.index("--file") + 1] if "--file" in sys.argv else ""
    lines = sys.argv[sys.argv.index("--lines") + 1] if "--lines" in sys.argv else ""
    lo, hi = (int(x) for x in lines.split("-")) if lines else (0, 1 << 30)
    top = int(sys.argv[sys.argv.index("--top") + 1]) if "--top" in sys.argv else 40
    root = ET.parse(path).getroot()
    events = {}
    for ev in root.iter("event"):
        i = int(ev.get("index"))
        events[i] = {
            "name": ev.findtext("displayname") or "",
            "file": (ev.findtext("filename") or "").rsplit("/", 1)[-1],
            "line": int(ev.findtext("line") or 0),
            "kind": KINDS.get(ev.findtext("type") or "", ""),
            "details": (ev.findtext("details") or "")[:60],
        }
    ranges = []
    for r in root.iter("range"):
        if r.get("duration") is None:
            continue
        i = int(r.get("eventIndex"))
        if i in events and events[i]["kind"]:
            ranges.append((int(r.get("startTime")), int(r.get("duration")), i))
    ranges.sort(key=lambda x: (x[0], -x[1]))
    incl = defaultdict(int)
    selft = defaultdict(int)
    count = defaultdict(int)
    stack = []  # (end, index) of the ranges open at this point
    for start, dur, i in ranges:
        while stack and stack[-1][0] <= start:
            stack.pop()
        incl[i] += dur
        count[i] += 1
        selft[i] += dur
        if stack:
            selft[stack[-1][1]] -= dur
        stack.append((start + dur, i))
    rows = []
    for i, e in events.items():
        if not count[i]:
            continue
        if want_file and e["file"] != want_file:
            continue
        if not lo <= e["line"] <= hi:
            continue
        rows.append((selft[i], incl[i], count[i], e))
    rows.sort(key=lambda r: -r[0])
    tot_self = sum(r[0] for r in rows)
    print(f"events kept: {len(rows)}; their self time {tot_self / 1e6:.1f} ms")
    print(f"{'self ms':>9} {'incl ms':>9} {'count':>6}  kind     where  details")
    for s, inc, c, e in rows[:top]:
        print(f"{s / 1e6:9.2f} {inc / 1e6:9.2f} {c:6d}  {e['kind']:<8} {e['file']}:{e['line']}  {e['details']}")


if __name__ == "__main__":
    main()
