#!/usr/bin/env python3
"""Write THIRD-PARTY-LICENSES.md beside this script: the licence texts of
the npm packages fluid-loader.js is bundled from.

Run it after rebuilding the bundle, from this folder, once `npm ci` has
filled node_modules:

    npm ci && npm run build && python3 third_party_licenses.py

Every package package-lock.json installs for the bundle (its dependencies,
not esbuild and the other build tools) is listed with its licence file, or,
for a package that ships none, the licence and author package.json names.
desktop/third_party_notices.py copies the result into OST desktop's
third-party notices and fails when it no longer matches package-lock.json.
"""
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
LICENSE_FILE = re.compile(r"^(licen[cs]e|copying)(\.(md|txt))?$", re.I)


def bundled_packages(lock):
    """(name, version, licence) of every non-dev package in the lock file."""
    out = []
    for path, info in lock["packages"].items():
        if not path or info.get("dev"):
            continue
        name = path.split("node_modules/")[-1]
        out.append((name, info["version"], info.get("license")))
    return sorted(out)


def main():
    lock = json.loads((HERE / "package-lock.json").read_text())
    modules = HERE / "node_modules"
    if not modules.is_dir():
        sys.exit("node_modules is missing: run `npm ci` here first")
    groups = {}  # licence text -> [package lines]
    for name, version, licence in bundled_packages(lock):
        pkg_dir = modules / name
        meta = json.loads((pkg_dir / "package.json").read_text())
        licence = licence or meta.get("license") or "see the package"
        files = sorted(f for f in pkg_dir.iterdir() if LICENSE_FILE.match(f.name))
        if files:
            text = files[0].read_text(errors="replace").replace("\r\n", "\n").strip()
        else:
            author = meta.get("author")
            if isinstance(author, dict):
                author = author.get("name")
            text = (
                f"{name} ships no licence file. Its package.json gives the licence as "
                f"{licence}" + (f" and the author as {author}" if author else "") + "."
            )
        groups.setdefault(text, []).append(f"{name} {version} ({licence})")
    out = [
        "# Third-party licences: fluid-loader.js",
        "",
        "Written by third_party_licenses.py from package-lock.json and the",
        "packages' own files. The packages fluid-loader.js is bundled from:",
        "",
    ]
    for name, version, licence in bundled_packages(lock):
        out.append(f"- {name} {version} ({licence or 'see below'})")
    for text, users in sorted(groups.items(), key=lambda g: g[1][0].lower()):
        out += ["", "## " + ", ".join(users), "", "````text", text, "````"]
    text = "\n".join(line.rstrip() for line in "\n".join(out).split("\n"))
    (HERE / "THIRD-PARTY-LICENSES.md").write_text(text + "\n")


if __name__ == "__main__":
    main()
