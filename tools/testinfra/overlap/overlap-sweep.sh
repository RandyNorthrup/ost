#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# overlap-sweep.sh: run OST's overlap and clipping scan (test-harness build) over views, window
# sizes and themes, and collect one JSON report per scan plus the pictures.
#
#   overlap-sweep.sh --bin <ost-desktop> --out <dir> [--profile NAME] [--views chat,calendar]
#                    [--sizes 1280x800,1000x720,820x600] [--themes light,dark,highContrast]
#                    [--qml <dir>] [--wait N] [--timeout SEC] [-- extra ost-desktop args]
#
# Runs where OST runs (linuxlt, a test PC's WSL through wslrun.sh, a sandbox from
# ../compositor-sandbox): one ost-desktop per theme with --overlap-test, which signs in with the
# profile's stored tokens, scans each view at each size and quits. --qml points OST_QML_DIR at a
# QML folder (a QML-only change on an older harness binary). The caller holds the profile's
# account lock (acct-ost-<account>.lock) for the whole run; the run only reads.
#
# Output: <out>/<theme>/overlap-<view>-<W>x<H>-<theme>.json (the scan's report: findings with
# rectangles, item paths, texts and reasons), the .png and -marked.png pictures beside them, and
# <out>/summary.tsv (scan, findings by kind). Exit 0 when every planned scan (views x sizes, per
# theme) ran and left its report (findings or not), 1 when a run failed, exited nonzero, timed out
# (--overlap-stay never quits, so it doesn't belong in a sweep) or skipped a scan, 3 when a scan
# found errors and --fail-on-errors was given.
set -euo pipefail
bin="" out="" profile="${OST_PROFILE:-}" views="chat,calendar" sizes="1280x800,1000x720,820x600"
themes="light,dark,highContrast" qml="" wait=2 tmo=600 failerr=0 extra=()
while [ $# -gt 0 ]; do
  case $1 in
    --bin) bin=$2; shift 2;; --out) out=$2; shift 2;; --profile) profile=$2; shift 2;;
    --views) views=$2; shift 2;; --sizes) sizes=$2; shift 2;; --themes) themes=$2; shift 2;;
    --qml) qml=$2; shift 2;; --wait) wait=$2; shift 2;; --timeout) tmo=$2; shift 2;;
    --fail-on-errors) failerr=1; shift;;
    --) shift; extra=("$@"); break;;
    *) echo "overlap-sweep: unknown option $1" >&2; exit 2;;
  esac
done
[ -x "$bin" ] || { echo "overlap-sweep: --bin <ost-desktop test-harness build> is required" >&2; exit 2; }
[ -n "$out" ] || { echo "overlap-sweep: --out <dir> is required" >&2; exit 2; }
mkdir -p "$out"
status=0
nviews=$(tr ',' '\n' <<<"$views" | grep -c .) nsizes=$(tr ',' '\n' <<<"$sizes" | grep -c .)
planned=$((nviews * nsizes))
printf 'scan\tfindings\tby kind\n' > "$out/summary.tsv"
# QML's disk cache on, as the app runs, in a new folder of this sweep's (removed at the end): a
# cache from another build or another --qml folder is never read (TASK-1136).
qcache=$(mktemp -d "${TMPDIR:-/tmp}/ost-sweep-qmlcache.XXXXXX")
trap 'rm -rf "$qcache"' EXIT
for theme in ${themes//,/ }; do
  dir="$out/$theme"; mkdir -p "$dir"; log="$dir/ost.log"
  env ${profile:+OST_PROFILE=$profile} ${qml:+OST_QML_DIR=$qml} QML_DISK_CACHE_PATH="$qcache" BROWSER=/bin/true \
      OST_CAMERA_DEVICE="${OST_CAMERA_DEVICE:-/dev/video99}" \
      timeout "$tmo" nice -n 10 "$bin" --overlap-test "--overlap-views=$views" "--overlap-sizes=$sizes" \
      "--overlap-wait=$wait" "--overlap-out=$dir" "--theme=$theme" ${extra[@]+"${extra[@]}"} >"$log" 2>&1 &
  pid=$!
  rc=0; wait "$pid" || rc=$?
  if ! grep -q "OVERLAP-DONE" "$log"; then
    echo "overlap-sweep: the $theme run did not finish (see $log)" >&2; status=1
  elif [ "$rc" != 0 ]; then
    # reports collected below all the same; a crash on the way out (or a timeout) still fails
    echo "overlap-sweep: the $theme run exited with status $rc$([ "$rc" = 124 ] && echo " (timed out)") (see $log)" >&2; status=1
  fi
  grep -a -o 'OVERLAP-SKIP .*' "$log" | sed "s/^/overlap-sweep: $theme: /" >&2 || true
  # one JSON file per scan, from the "OVERLAP <name> <json>" lines
  while read -r _ name json; do
    printf '%s\n' "$json" > "$dir/overlap-$name.json"
    n=$(jq '.findings | length' <<<"$json")
    printf '%s\t%s\t%s\n' "$name" "$n" "$(jq -c '.counts' <<<"$json")" >> "$out/summary.tsv"
    if [ "$failerr" = 1 ] && [ "$(jq '[.findings[] | select(.severity == "error")] | length' <<<"$json")" -gt 0 ]; then
      [ $status = 0 ] && status=3
    fi
  done < <(grep -a -o 'OVERLAP [a-zA-Z0-9_.-]* {.*}' "$log")
  # every planned scan must have run and left its report
  reports=$(grep -a -c 'OVERLAP [a-zA-Z0-9_.-]* {.*}' "$log" || true)
  if [ "$reports" -lt "$planned" ]; then
    echo "overlap-sweep: the $theme run left $reports of $planned scan reports (see $log)" >&2; status=1
  fi
done
column -t -s $'\t' "$out/summary.tsv" 2>/dev/null || cat "$out/summary.tsv"
exit $status
