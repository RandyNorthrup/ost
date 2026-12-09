#!/usr/bin/env python3
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
"""The Fluent UI System Icons vendored in desktop/assets/icons.

desktop/assets/icons/fluent-sources.tsv names, for every icon taken from
Microsoft's Fluent UI System Icons (MIT, icons/LICENSE), the upstream SVG
it is: the release, and the file under that release's commit (the header
pins each release to its commit). Most icons are the upstream file byte
for byte, from release 1.1.347. Some are an earlier release's drawing,
where Teams still draws the older one. A few change only the root
element's size and viewBox (a 20 px glyph drawn in a 16 px box) or the
fill colour, as the "change" column says. Every other icons/*.svg must
have its own row in desktop/assets/NOTICE.md.

    python3 desktop/fluent_icons.py --check
        offline: every icon has a source (fluent-sources.tsv or a
        NOTICE.md row), and every fluent-sources.tsv row's file exists
        (third_party_notices.py runs this, so CI does)
    python3 desktop/fluent_icons.py --verify [--upstream DIR]
        each listed icon is exactly what its row makes of the upstream
        file; DIR holds <release>/assets/... trees (without it, the
        files are downloaded from GitHub at the pinned commits)
    python3 desktop/fluent_icons.py --write [--upstream DIR]
        rewrite the listed icons from upstream
"""
import fnmatch
import pathlib
import re
import sys
import tarfile
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
ICONS = ROOT / "desktop" / "assets" / "icons"
MANIFEST = ICONS / "fluent-sources.tsv"
NOTICE = ROOT / "desktop" / "assets" / "NOTICE.md"
REPO = "microsoft/fluentui-system-icons"


def manifest():
    """({release: commit}, [(icon, release, upstream path, change)])."""
    commits, rows = {}, []
    for line in MANIFEST.read_text().splitlines():
        if line.startswith("#"):
            m = re.match(r"#\s*release (\S+): commit ([0-9a-f]{40})\s*$", line)
            if m:
                commits[m.group(1)] = m.group(2)
            continue
        if line.strip():
            rows.append(tuple(line.split("\t")))
    return commits, rows


def notice_patterns():
    """The icons/… names and globs that NOTICE.md's rows name, besides
    the Fluent UI System Icons row (icons/*.svg)."""
    pats = []
    for line in NOTICE.read_text().splitlines():
        if not line.startswith("| `"):
            continue
        for a in re.findall(r"`([^`]+)`", line.split("|")[1]):
            if a.startswith("icons/") and a != "icons/*.svg":
                pats.append(a[len("icons/"):])
    return pats


def make(svg, change):
    """The icon a row makes of the upstream SVG text."""
    if change == "-":
        return svg
    for part in change.split(";"):
        key, _, value = part.strip().partition(" ")
        if key == "fill":
            svg = svg.replace('fill="#212121"', f'fill="{value}"')
        elif key == "frame":
            # "frame W H X Y VW VH": the root's width, height and viewBox.
            w, h, x, y, vw, vh = value.split()
            head = re.match(r"<svg[^>]*>", svg).group(0)
            new = re.sub(r'\swidth="[^"]*"', f' width="{w}"', head, count=1)
            new = re.sub(r'\sheight="[^"]*"', f' height="{h}"', new, count=1)
            new = re.sub(r'\sviewBox="[^"]*"', f' viewBox="{x} {y} {vw} {vh}"', new, count=1)
            svg = new + svg[len(head):]
        else:
            raise SystemExit(f"fluent-sources.tsv: unknown change {part!r}")
    return svg


def check():
    commits, rows = manifest()
    problems = []
    listed = {r[0] for r in rows}
    if len(listed) != len(rows):
        problems.append("fluent-sources.tsv lists an icon twice")
    for row in rows:
        if len(row) != 4:
            problems.append(f"fluent-sources.tsv: bad row {row!r}")
            continue
        icon, release, upstream, change = row
        if not (ICONS / icon).is_file():
            problems.append(f"fluent-sources.tsv: icons/{icon} doesn't exist")
        if release not in commits:
            problems.append(f"fluent-sources.tsv: {icon}: release {release} has no commit in the header")
        if not re.fullmatch(r"assets/[^/]+(/[a-z]{2}(-[a-z]+)?)?/SVG/ic_fluent_\w+\.svg", upstream):
            problems.append(f"fluent-sources.tsv: {icon}: bad upstream path {upstream}")
    pats = notice_patterns()
    for f in sorted(p.name for p in ICONS.glob("*.svg")):
        named = any(fnmatch.fnmatch(f, p) for p in pats)
        if f in listed and named:
            problems.append(f"icons/{f} is in fluent-sources.tsv and in a NOTICE.md row")
        elif f not in listed and not named:
            problems.append(f"icons/{f} has no source: add it to icons/fluent-sources.tsv or a NOTICE.md row")
    return problems


def fetch(commit, files, dest):
    """Extract the named upstream files at commit into dest."""
    want = set(files)
    url = f"https://codeload.github.com/{REPO}/tar.gz/{commit}"
    with urllib.request.urlopen(url, timeout=600) as resp, tarfile.open(fileobj=resp, mode="r|gz") as tar:
        for member in tar:
            rel = member.name.split("/", 1)[-1]
            if member.isfile() and rel in want:
                out = dest / rel
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(tar.extractfile(member).read())


def main():
    args = sys.argv[1:]
    if "--check" in args:
        problems = check()
        if problems:
            sys.exit("\n".join(problems))
        return
    if "--verify" not in args and "--write" not in args:
        sys.exit(__doc__)
    commits, rows = manifest()
    tmp = None
    if "--upstream" in args:
        up = pathlib.Path(args[args.index("--upstream") + 1])
    else:
        tmp = tempfile.TemporaryDirectory()
        up = pathlib.Path(tmp.name)
        for release, commit in commits.items():
            files = [r[2] for r in rows if r[1] == release] + ["LICENSE"]
            fetch(commit, files, up / release)
    bad = []
    for release in commits:
        lic = up / release / "LICENSE"
        if lic.exists() and lic.read_bytes() != (ICONS / "LICENSE").read_bytes():
            bad.append(f"icons/LICENSE differs from release {release}'s LICENSE")
    for icon, release, upstream, change in rows:
        want = make((up / release / upstream).read_bytes().decode(), change).encode()
        path = ICONS / icon
        if "--write" in args:
            if not path.exists() or path.read_bytes() != want:
                path.write_bytes(want)
        elif path.read_bytes() != want:
            bad.append(f"icons/{icon} isn't release {release}'s {upstream} ({change})")
    if bad:
        sys.exit("\n".join(bad))
    done = "written from" if "--write" in args else "match"
    print(f"{len(rows)} icons {done} {REPO} ({', '.join(sorted(commits))})")


if __name__ == "__main__":
    main()
