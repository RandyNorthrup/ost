#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Write desktop/packaging/flatpak/cargo-sources.json, the Flatpak's crate
# sources (every crate Cargo.lock takes from crates.io, with its checksum),
# from Cargo.lock:
#
#   sh desktop/packaging/flatpak/cargo-sources.sh    (or: just flatpak-sources)
#
# The file is generated, not committed: release.yml's Flatpak job runs this
# before it builds, and a Flatpak built by hand from the manifest needs it
# run first. (Committed, it drifted from Cargo.lock whenever a dependency
# moved, and nothing noticed.)
#
# flatpak-cargo-generator.py at an exact commit of flatpak-builder-tools, and
# its SHA-256; its Python dependencies are locked with hashes in
# cargo-generator-requirements.txt. Needs curl and python3 with venv.
set -eu
GENERATOR_URL=https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/41c20aa10819cdb2a4f3ca171758a96d1955c018/cargo/flatpak-cargo-generator.py
GENERATOR_SHA256=0a2db6be87d75910facef28ab46d4d6460802e8419ab850d0caa6a364d26b380
SRC=$(cd "$(dirname "$0")/../../.." && pwd)
G=$(mktemp -d)
trap 'rm -rf "$G"' EXIT
mkdir -p "$G/bin"
curl -fsSL --retry 5 --retry-all-errors --connect-timeout 30 -o "$G/bin/flatpak-cargo-generator.py" "$GENERATOR_URL"
echo "$GENERATOR_SHA256  $G/bin/flatpak-cargo-generator.py" | sha256sum -c --quiet -
python3 -I -m venv "$G/venv"
# -I: a container image's PYTHONPATH (its own site-packages) stays out.
"$G/venv/bin/python" -I -m pip install -q --require-hashes --only-binary :all: \
  -r "$SRC/desktop/packaging/flatpak/cargo-generator-requirements.txt"
"$G/venv/bin/python" -I "$G/bin/flatpak-cargo-generator.py" "$SRC/Cargo.lock" \
  -o "$SRC/desktop/packaging/flatpak/cargo-sources.json"
echo "desktop/packaging/flatpak/cargo-sources.json from Cargo.lock"
