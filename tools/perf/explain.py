#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""Explain a benchmark run's log: for each PERF measurement, the network
requests (RUST_LOG=…,ost_net=debug lines) logged since the PERF line before
it, slowest first, and their count and summed time.

    tools/perf/explain.py RUN.log [--metric open_channel] [--top 8]

The PERF lines come from QML and have no timestamp; the order of stderr
lines places each request inside a measurement's window, which is enough
to see what an open waited on (a slow page, a request chain, a token mint).
"""

import argparse
import re

ANSI = re.compile(r"\x1b\[[0-9;]*m")
REQ = re.compile(r"ost_net: (GET|POST|PUT|PATCH|DELETE) (\S+) .*?status=(\d+).*?ms=(\d+)")
MINT = re.compile(r"ost_net: token minted for (\S+) ms=(\d+)")
CONN = re.compile(r"ost_net: new connection .*?ms=(\d+)")
PERF = re.compile(r"PERF (\S+)(.*)$")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("log")
    ap.add_argument("--metric", default="")
    ap.add_argument("--top", type=int, default=8)
    args = ap.parse_args()
    window = []
    with open(args.log, errors="replace") as f:
        for raw in f:
            line = ANSI.sub("", raw.rstrip("\n"))
            m = REQ.search(line)
            if m:
                window.append((int(m.group(4)), f"{m.group(1)} {m.group(2)} {m.group(3)}"))
                continue
            m = MINT.search(line)
            if m:
                window.append((int(m.group(2)), f"token mint {m.group(1)}"))
                continue
            m = CONN.search(line)
            if m:
                window.append((int(m.group(1)), "new TCP+TLS connection"))
                continue
            m = PERF.search(line)
            if not m:
                continue
            name, rest = m.group(1), m.group(2).strip()
            if not args.metric or name.startswith(args.metric):
                total = sum(ms for ms, _ in window)
                print(f"PERF {name} {rest}  [{len(window)} requests, {total} ms summed]")
                for ms, what in sorted(window, reverse=True)[: args.top]:
                    print(f"    {ms:6d} ms  {what}")
            window = []


if __name__ == "__main__":
    main()
