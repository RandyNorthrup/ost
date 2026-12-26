# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Every curl in the workflows and scripts retries any error, into a file.

`--retry` alone retries only timeouts and HTTP 408, 429 and 5xx: a reset
connection failed a build at once (#1009's first build, a release rebuild's
AppImage step). So every curl command carries `--retry-all-errors`, and
writes with -o/-O (--output, --remote-name): curl takes back what a failed
try wrote to its output file, but not what it wrote to stdout or a pipe.

Read: workflows and every *.sh, Justfile and Dockerfile in the tree, but
tools/perf (measuring scripts run by hand). A curl counts at the start of a
command: a line, after ; & | ( { ` ! or $(, or after if, then, do, else,
elif, while, until, exec or run:. A command runs to an unquoted ; & | or
newline, or the ) that closes its $( ; lines ending in a backslash join.
Comments don't count. Run from the top of the repository (tools/lint/lint.sh
curl; its tests are tools/lint/test_curl_retries.py).
"""
import os
import re
import sys

SKIP_DIRS = {".git", "target", "node_modules", "build", "out"}
SKIP_PATHS = {os.path.join("tools", "perf")}
START = re.compile(
    r"(?:^|[;&|({`!]|\$\(|\b(?:if|then|do|else|elif|while|until|exec|run:)\s)\s*curl(?=\s|$)"
)


def wanted(path):
    name = os.path.basename(path)
    if path.startswith(".github" + os.sep):
        return name.endswith((".yml", ".yaml"))
    return name.endswith(".sh") or name == "Justfile" or name.startswith("Dockerfile")


def files(top="."):
    for root, dirs, names in os.walk(top):
        rel = os.path.relpath(root, top)
        dirs[:] = sorted(
            d for d in dirs
            if d not in SKIP_DIRS
            and (not d.startswith(".") or d == ".github")
            and os.path.normpath(os.path.join(rel, d)) not in SKIP_PATHS
        )
        for n in sorted(names):
            p = os.path.normpath(os.path.join(rel, n))
            if wanted(p):
                yield p


def logical_lines(text):
    """(first line number, line) with backslash-newlines joined; comments out."""
    out, buf, first = [], "", 0
    for i, line in enumerate(text.splitlines(), 1):
        if not buf:
            first = i
            if line.lstrip().startswith("#"):
                continue
        if line.endswith("\\"):
            buf += line[:-1] + " "
            continue
        out.append((first, buf + line))
        buf = ""
    if buf:
        out.append((first, buf))
    return out


def command_at(line, start):
    """The command's text from `start` to its unquoted end."""
    quote, depth, i = None, 0, start
    while i < len(line):
        c = line[i]
        if quote:
            if c == quote:
                quote = None
            elif c == "\\" and quote == '"':
                i += 1
        elif c in "'\"":
            quote = c
        elif c == "\\":
            i += 1
        elif line.startswith("$(", i):
            depth += 1
            i += 1
        elif c == ")":
            if depth == 0:
                break
            depth -= 1
        elif c in ";&|" or (c == "#" and line[i - 1] in " \t"):
            break
        i += 1
    return line[start:i]


def words(command):
    """The command's words, quotes kept: enough to tell options apart."""
    return re.findall(r"""(?:'[^']*'|"(?:\\.|[^"\\])*"|[^\s'"])+""", command)


def writes_a_file(ws):
    for w in ws[1:]:
        if w in ("--output", "--remote-name", "--remote-name-all", "--output-dir") or w.startswith("--output="):
            return True
        if re.fullmatch(r"-[A-Za-z]*[oO][^\s]*", w) and not w.startswith("--"):
            return True
    return False


def findings(path, text):
    out = []
    for n, line in logical_lines(text):
        for m in START.finditer(line):
            cmd = command_at(line, m.end() - len("curl"))
            ws = words(cmd)
            missing = []
            if "--retry-all-errors" not in ws:
                missing.append("no --retry-all-errors")
            if not writes_a_file(ws):
                missing.append("writes to stdout (use -o <file>)")
            if missing:
                out.append(f"{path}:{n}: {'; '.join(missing)}: {cmd.strip()[:120]}")
    return out


def main(argv):
    top = argv[1] if len(argv) > 1 else "."
    found, seen = [], 0
    for p in files(top):
        with open(os.path.join(top, p), encoding="utf-8", errors="replace") as f:
            text = f.read()
        seen += 1
        found += findings(p, text)
    if not seen:
        print("curl_retries: no workflow or script found here (run from the top of the repository)")
        return 2
    if found:
        print("\n".join(found))
        print(f"::error::{len(found)} curl command(s) that a reset connection or a retry can break: "
              "every curl takes --retry <n> --retry-all-errors and writes with -o <file> (tools/lint/curl_retries.py)")
        return 1
    print("curl_retries: every curl retries any error and writes to a file")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
