# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT

"""Every curl in the workflows and scripts retries any error, into a file.

`--retry` alone retries only timeouts and HTTP 408, 429 and 5xx: a reset
connection failed a build at once (#1009's first build, a release rebuild's
AppImage step). So every curl command carries `--retry <n>` with a literal
n of 1 or more (`--retry=<n>` too) and `--retry-all-errors`, which retries
nothing without it; and it writes to a file: -o/--output with a file name
(not -, /dev/stdout or no value at all), -O, --remote-name or
--remote-name-all. --output-dir alone only says where such a file goes.
curl takes back what a failed try wrote to its output file, but not what
it wrote to stdout or a pipe. The value of every option that takes one is
read as that option's, so `-H "-o x"` names no file.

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


# Short options that take a value (curl --help all); in a cluster such
# as -fsSLo the rest of the word, or else the next word, is the value.
SHORT_VALUE = set("AbcCdDeEFHKmoPQrtTuUwxXyYz")
# Long options that take a value, as far as this check needs to skip them.
LONG_VALUE = {
    "--output", "--output-dir", "--retry", "--retry-delay", "--retry-max-time",
    "--connect-timeout", "--max-time", "--header", "--data", "--data-raw",
    "--data-binary", "--data-urlencode", "--form", "--user", "--request",
    "--proto", "--proto-redir", "--user-agent", "--write-out", "--cacert",
    "--capath", "--cert", "--key", "--config", "--cookie", "--cookie-jar",
    "--referer", "--range", "--upload-file", "--proxy", "--resolve",
    "--connect-to", "--dump-header", "--limit-rate", "--max-filesize",
    "--speed-limit", "--speed-time", "--interface", "--netrc-file",
}
STDOUT = {"-", "/dev/stdout", "/dev/fd/1", "/proc/self/fd/1"}


QUOTED = re.compile(r"'([^']*)'|\"((?:\\.|[^\"\\])*)\"")


def unquote(w):
    return QUOTED.sub(lambda m: m.group(1) if m.group(1) is not None else m.group(2), w)


def options(ws):
    """(option, value) for each option of the command; value None if it takes none."""
    out, i = [], 1
    while i < len(ws):
        w = unquote(ws[i])
        i += 1
        if w.startswith("--"):
            name, eq, val = w.partition("=")
            if eq:
                out.append((name, val))
            elif name in LONG_VALUE:
                out.append((name, unquote(ws[i]) if i < len(ws) else None))
                i += 1
            else:
                out.append((name, None))
        elif w.startswith("-") and len(w) > 1:
            for k, c in enumerate(w[1:], 1):
                if c in SHORT_VALUE:
                    if k + 1 < len(w):
                        out.append(("-" + c, w[k + 1:]))
                    else:
                        out.append(("-" + c, unquote(ws[i]) if i < len(ws) else None))
                        i += 1
                    break
                out.append(("-" + c, None))
    return out


def problems(ws):
    opts = options(ws)
    found = []
    retries = [v for o, v in opts if o == "--retry"]
    count = retries[-1] if retries else None
    if count is None or not count.isdigit() or int(count) < 1:
        found.append("no --retry <n> with a literal n of 1 or more" if count is None
                     else f"--retry {count}: not a literal count of 1 or more")
    if "--retry-all-errors" not in (o for o, _ in opts):
        found.append("no --retry-all-errors")
    to_file = False
    for o, v in opts:
        if o in ("-O", "--remote-name", "--remote-name-all"):
            to_file = True
        elif o in ("-o", "--output"):
            to_file = v is not None and v != "" and v not in STDOUT
    if not to_file:
        found.append("writes to stdout (use -o <file>)")
    return found


def findings(path, text):
    out = []
    for n, line in logical_lines(text):
        for m in START.finditer(line):
            cmd = command_at(line, m.end() - len("curl"))
            missing = problems(words(cmd))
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
