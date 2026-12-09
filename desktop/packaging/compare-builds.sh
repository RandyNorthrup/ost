#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Compare two builds of the same release file by file, by SHA-256
# (docs/security/reproducible-builds.md):
#
#   sh desktop/packaging/compare-builds.sh <dir A> <dir B> [report dir]
#
# Every file in <dir A> must be in <dir B> with the same bytes, and <dir B>
# must have no others (but a build's .buildinfo and .changes, which aren't
# published). For each file that differs, diffoscope (when it's
# installed) writes what differs to <report dir>/<file>.diffoscope.txt
# (default: ./diffoscope). Exits 1 when any file differs, is missing or is
# extra.
#
# To check a release against your own rebuild, put the downloaded files in
# one folder and your build's in the other. GitHub publishes a "~" in a
# file name as "." (the .debs' 1~ubuntu26.04), so a name with "." on one
# side matches the same name with "~" on the other.
set -eu
A=$1
B=$2
R=${3:-diffoscope}
[ -d "$A" ] && [ -d "$B" ] || { echo "usage: $0 <dir A> <dir B> [report dir]" >&2; exit 2; }
# A file name as GitHub publishes it ("~" as ".").
published() { printf '%s' "$1" | tr '~' '.'; }
# The file in $B that is $1 (by name, else by its published name).
in_b() {
  if [ -f "$B/$1" ]; then printf '%s' "$B/$1"; return; fi
  want=$(published "$1")
  for fb in "$B"/*; do
    if [ -f "$fb" ] && [ "$(published "$(basename "$fb")")" = "$want" ]; then printf '%s' "$fb"; return; fi
  done
}
status=0
n=0
matched=""
for fa in "$A"/*; do
  [ -f "$fa" ] || continue
  f=$(basename "$fa")
  n=$((n + 1))
  fb=$(in_b "$f")
  if [ -z "$fb" ]; then
    echo "MISSING  $f (only in $A)"
    status=1
    continue
  fi
  matched="$matched
$(basename "$fb")"
  if [ "$(basename "$fb")" != "$f" ]; then echo "         $f is $(basename "$fb") in $B"; fi
  ha=$(sha256sum "$fa" | cut -d' ' -f1)
  hb=$(sha256sum "$fb" | cut -d' ' -f1)
  if [ "$ha" = "$hb" ]; then
    echo "SAME     $ha  $f"
  else
    echo "DIFFERS  $f"
    echo "         $ha  $A"
    echo "         $hb  $B"
    status=1
    if command -v diffoscope >/dev/null; then
      mkdir -p "$R"
      # diffoscope exits 1 when the files differ, which is known here.
      diffoscope --text "$R/$f.diffoscope.txt" --max-report-size 20000000 \
        --max-diff-block-lines 200 --exclude-directory-metadata=no "$fa" "$fb" || true
      echo "         diffoscope: $R/$f.diffoscope.txt"
      head -n 60 "$R/$f.diffoscope.txt" | sed 's/^/         | /'
    fi
  fi
done
for fb in "$B"/*; do
  [ -f "$fb" ] || continue
  # dpkg-buildpackage's own records of a build (build-deb.sh leaves them
  # beside the .debs) aren't release files.
  case $fb in *.buildinfo | *.changes) continue ;; esac
  if ! printf '%s\n' "$matched" | grep -qxF -- "$(basename "$fb")"; then
    echo "EXTRA    $(basename "$fb") (only in $B)"
    status=1
  fi
done
[ "$n" -gt 0 ] || { echo "no files in $A" >&2; exit 2; }
if [ "$status" = 0 ]; then echo "all $n files are bit-for-bit the same"; fi
exit $status
