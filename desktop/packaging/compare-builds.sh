#!/bin/sh
# Compare two builds of the same release file by file, by SHA-256
# (docs/security/reproducible-builds.md):
#
#   sh desktop/packaging/compare-builds.sh <dir A> <dir B> [report dir]
#
# Every file in <dir A> must be in <dir B> with the same bytes. For each
# file that differs, diffoscope (when it's installed) writes what differs to
# <report dir>/<file>.diffoscope.txt (default: ./diffoscope). Exits 1 when
# any file differs or is missing.
#
# To check a release against your own rebuild, put the downloaded files in
# one folder and your build's in the other.
set -eu
A=$1
B=$2
R=${3:-diffoscope}
[ -d "$A" ] && [ -d "$B" ] || { echo "usage: $0 <dir A> <dir B> [report dir]" >&2; exit 2; }
status=0
n=0
for fa in "$A"/*; do
  [ -f "$fa" ] || continue
  f=$(basename "$fa")
  n=$((n + 1))
  fb=$B/$f
  if [ ! -f "$fb" ]; then
    echo "MISSING  $f (only in $A)"
    status=1
    continue
  fi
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
[ "$n" -gt 0 ] || { echo "no files in $A" >&2; exit 2; }
if [ "$status" = 0 ]; then echo "all $n files are bit-for-bit the same"; fi
exit $status
