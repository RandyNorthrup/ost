#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# CI's performance regression guard (docs/perf/benchmarks.md): start a
# test-harness ost-desktop headless (offscreen QPA, a fresh home: no
# account, so it needs no network sign-in) with --perf-test --perf-startup,
# three times, and fail when the median time to Main.qml created
# (qml_ready) or to the first frame (first_frame) is over its limit, or
# when it crashes, hangs or skips closing its web views on the way out.
#
#   sh tools/perf/ci_guard.sh target/debug/ost-desktop
#
# Each start also has to load its QML cleanly: Qt's and QML's warnings and
# errors (a type that won't load, an import cycle, a TypeError in a binding
# at start-up) are compared with tools/perf/startup-warnings.txt, the ones
# main has, and any other fails the guard. CI_GUARD_UPDATE=1 rewrites that
# list from these runs (after fixing warnings: it may only shrink);
# CI_GUARD_RUNS sets how many starts (default 3). The starts use a UTF-8
# locale (C.UTF-8), as users' sessions do: CI's container has none, and Qt
# warns about the plain C locale.
#
# The limits are generous on purpose (a debug build on a 4-core hosted
# runner): they catch a startup that got several times slower (something
# heavy moved onto the UI thread, a QML import cycle), not noise.
# PERF_GUARD_QML_READY_MS (default 60000) and PERF_GUARD_FIRST_FRAME_MS
# (default 65000) override them. They are about 2.5 times CI's first runs
# (2026-12-03: qml_ready 23.3-24.2 s, first_frame 24.2-25.1 s); lower them
# as TASK-0491 makes the startup faster.
set -eu
# Epoch milliseconds: %s%N less the nanoseconds' last six digits. Not %3N:
# uutils' date (Ubuntu 25.10 and later, CI's image) drops %N's leading
# zeros before taking three digits, so 0.042 s read as 420 ms, and a
# launch in the first tenth of a second was timed from up to a second
# too late (a negative qml_ready, 2026-12-08).
epoch_ms() { ns=$(date +%s%N); echo "${ns%??????}"; }
bin=${1:?usage: ci_guard.sh <ost-desktop built with --features test-harness>}
qml_limit=${PERF_GUARD_QML_READY_MS:-60000}
frame_limit=${PERF_GUARD_FIRST_FRAME_MS:-65000}
baseline=${CI_GUARD_BASELINE:-$(cd "$(dirname "$0")" && pwd)/startup-warnings.txt}
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
qml=""; frame=""
i=0
while [ "$i" -lt "${CI_GUARD_RUNS:-3}" ]; do
  i=$((i + 1))
  H="$T/home$i"
  mkdir -p "$H/run"
  chmod 700 "$H/run"
  t0=$(epoch_ms)
  set +e
  env HOME="$H" XDG_RUNTIME_DIR="$H/run" XDG_CONFIG_HOME="$H/config" XDG_STATE_HOME="$H/state" \
    XDG_CACHE_HOME="$H/cache" XDG_DATA_HOME="$H/data" BROWSER=/bin/true \
    QT_QPA_PLATFORM=offscreen QTWEBENGINE_DISABLE_SANDBOX=1 LANG=C.UTF-8 \
    QT_MESSAGE_PATTERN='qtmsg %{type}: %{if-category}%{category}: %{endif}%{message}' \
    timeout -k 5 240 "$bin" --perf-test --perf-startup "--perf-t0=$t0" >"$T/run$i.log" 2>&1
  status=$?
  set -e
  q=$(sed -n 's/.*PERF qml_ready \(-\{0,1\}[0-9][0-9]*\).*/\1/p' "$T/run$i.log" | head -n 1)
  f=$(sed -n 's/.*PERF first_frame \(-\{0,1\}[0-9][0-9]*\).*/\1/p' "$T/run$i.log" | head -n 1)
  echo "run $i: exit $status, qml_ready ${q:-none} ms, first_frame ${f:-none} ms"
  if [ -z "$q" ]; then
    echo "::error::ost-desktop --perf-test --perf-startup logged no qml_ready; its output:"
    cat "$T/run$i.log"
    exit 1
  fi
  # (No first frame by --perf-startup-deadline: "first_frame timeout".)
  if [ -z "$f" ]; then
    echo "::error::no first frame within the deadline (run $i); its output:"
    cat "$T/run$i.log"
    exit 1
  fi
  # A time before the launch is no timing: --perf-t0 or the clock is
  # wrong (the wall clock stepped back). Fail rather than count it.
  if [ "$q" -lt 0 ] || [ "$f" -lt 0 ]; then
    echo "::error::run $i timed itself from after its launch (qml_ready $q ms, first_frame $f ms, --perf-t0=$t0): the time origin is wrong, not the startup; its output:"
    cat "$T/run$i.log"
    exit 1
  fi
  # It quits on its own once timed (exit 0): a crash or a hang on the way
  # out (139, 134, timeout's 124) fails too, even after its timings.
  if [ "$status" -ne 0 ]; then
    echo "::error::ost-desktop --perf-test --perf-startup exited $status (run $i); its output:"
    cat "$T/run$i.log"
    exit 1
  fi
  # The way out closed the web views and profiles (src/webengine.cpp's
  # ost_quit_web_begin and ost_quit_web_finish ran; TASK-0591).
  if ! grep -qs "quit: web views and profiles closed" "$H/state/ost/ost-desktop.log"; then
    echo "::error::ost-desktop's log has no \"quit: web views and profiles closed\" (run $i); its output:"
    cat "$T/run$i.log"
    exit 1
  fi
  qml="$qml $q"
  frame="$frame $f"
done
# Qt's and QML's warnings, criticals and fatals from every start (tagged
# "qtmsg <type>:" by QT_MESSAGE_PATTERN, with the lines that continue one:
# indented, or a qrc:/file: location), less the harness's own PERF lines,
# with this run's homes as $HOME and numbers and addresses as N and ADDR, so
# one start's timings or line numbers don't make a warning new.
seen=$T/warnings.txt
for f in "$T"/run*.log; do
  awk '
    /^qtmsg (warning|critical|fatal): / { sub(/^qtmsg [a-z]+: /, ""); keep = ($0 !~ /^qml: PERF /); if (keep) print; next }
    /^qtmsg / { keep = 0; next }
    keep && /^([ \t]|qrc:|file:)/ { print; next }
    { keep = 0 }
  ' "$f"
done | sed -E "s#$T/home[0-9]+#\$HOME#g; s/0x[0-9a-fA-F]+/ADDR/g; s/[0-9]+/N/g; s/[[:space:]]+\$//" | LC_ALL=C sort -u > "$seen"
if [ "${CI_GUARD_UPDATE:-}" = 1 ]; then
  { grep '^#' "$baseline" 2>/dev/null || true; cat "$seen"; } > "$T/baseline.new"
  cp "$T/baseline.new" "$baseline"
  echo "wrote the $(grep -c . "$seen" || true) kinds of start-up warnings to $baseline"
else
  { grep -v '^#' "$baseline" 2>/dev/null || true; } | grep . > "$T/allowed" || true
  new=$(grep -vxFf "$T/allowed" "$seen" || true)
  gone=$(grep -vxFf "$seen" "$T/allowed" || true)
  [ -z "$gone" ] || printf '%s\n' "$gone" | while IFS= read -r l; do
    echo "::notice::a listed start-up warning didn't show (if it's gone for good, CI_GUARD_UPDATE=1 drops it): $l"
  done
  if [ -n "$new" ]; then
    printf '%s\n' "$new" | while IFS= read -r l; do
      echo "::error::a QML/Qt warning main doesn't have at start-up (tools/perf/startup-warnings.txt): $l"
    done
    echo "Every start's Qt and QML warnings, most frequent first:"
    grep -h '^qtmsg \(warning\|critical\|fatal\): ' "$T"/run*.log | sort | uniq -c | sort -rn | head -n 40
    exit 1
  fi
  echo "start-up warnings: $(grep -c . "$seen" || true) kinds, all on main's list"
fi
# shellcheck disable=SC2086  # $1 is a space-separated list of numbers, split on purpose
median() { printf '%s\n' $1 | sort -n | awk '{a[NR]=$1} END {if (NR) print a[int((NR+1)/2)]}'; }
mq=$(median "$qml")
echo "median qml_ready: $mq ms (limit $qml_limit ms)"
[ "$mq" -le "$qml_limit" ] || { echo "::error::startup regression: Main.qml took $mq ms (limit $qml_limit ms)"; exit 1; }
mf=$(median "$frame")
echo "median first_frame: $mf ms (limit $frame_limit ms)"
[ "$mf" -le "$frame_limit" ] || { echo "::error::startup regression: the first frame took $mf ms (limit $frame_limit ms)"; exit 1; }
