#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# The stuck-quit guard (TASK-1202, src/native.cpp): SIGTERM ends OST even
# when its main thread is stuck outside the event loop (Qt's PipeWire device
# list waiting forever during the window's load; OST ignored SIGTERM until
# systemd killed it 90 s later), and never cuts off a quit the event loop
# took, however long it takes.
#   1. --quit-signal-stuck-test: the main thread stuck for good right after
#      the signal setup. After SIGTERM OST must end by that signal (status
#      143) within 20 s (the guard's 10 s, then the signal's default action),
#      saying why.
#   2. --quit-signal-test --quit-signal-slow-test: --check-web's page open,
#      and a quit that takes 12 s after the event loop took the signal. It
#      must end normally (status 0) through its teardown, after those 12 s,
#      with no word from the guard.
#
#   sh tools/ci/quit-signal-guard-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
pid=""
fail() { echo "error: $1" >&2; cat "$d/out" >&2; [ -n "$pid" ] && kill -KILL "$pid" 2>/dev/null; rm -rf "$d"; exit 1; }
start() {
  rm -rf "${d:?}/home"; mkdir -p "$d/home"; mkdir -m 700 "$d/home/run"
  env HOME="$d/home" XDG_RUNTIME_DIR="$d/home/run" XDG_CONFIG_HOME="$d/home/config" XDG_STATE_HOME="$d/home/state" \
    XDG_CACHE_HOME="$d/home/cache" XDG_DATA_HOME="$d/home/data" BROWSER=/bin/true RUST_LOG=info \
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    "$bin" "$@" > "$d/out" 2>&1 &
  pid=$!
}
waitfor() {  # waitfor <text> <what>
  i=0
  until grep -q "$1" "$d/out"; do
    kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended before $2"
    i=$((i + 1)); [ $i -lt 240 ] || fail "not $2 after 120 s"
    sleep 0.5
  done
}
ended_within() {  # ended_within <s>: seconds it took, or fail
  t0=$(date +%s); i=0
  while kill -0 "$pid" 2>/dev/null; do
    i=$((i + 1)); [ $i -lt $(($1 * 2)) ] || fail "ost-desktop still running $1 s after SIGTERM"
    sleep 0.5
  done
  took=$(($(date +%s) - t0))
}

# 1. Stuck: ended by the guard.
start --quit-signal-stuck-test
waitfor 'quit-signal-stuck-test: the main thread is stuck' "its main thread was stuck"
sleep 1
kill -TERM "$pid"
ended_within 20
wait "$pid"; status=$?
[ "$status" = 143 ] || fail "stuck: ost-desktop exited $status after SIGTERM, not 143 (ended by SIGTERM)"
grep 'quit: signal 15 not taken by the main thread' "$d/out" || fail "stuck: no line saying why it ended"
echo "stuck: ost-desktop ended by SIGTERM in $took s (status 143)"

# 2. A slow quit the event loop took: not cut off.
start --quit-signal-test --quit-signal-slow-test
waitfor 'check-web: staying' "its page opened"
kill -TERM "$pid"
ended_within 60
wait "$pid"; status=$?
[ "$status" = 0 ] || fail "slow quit: ost-desktop exited $status after SIGTERM, not 0"
[ "$took" -ge 12 ] || fail "slow quit: ended after $took s, before its 12 s quit"
grep -q 'quit-signal-slow-test: the quit takes 12 s' "$d/out" || fail "slow quit: the slow part didn't run"
grep -q 'not taken by the main thread' "$d/out" && fail "slow quit: the guard spoke up"
cat "$d/out" "$d"/home/state/ost/*.log 2>/dev/null | grep 'quit: web views and profiles closed' > /dev/null \
  || fail "slow quit: no teardown line"
echo "slow quit: ost-desktop quit through its teardown in $took s (status 0), the guard silent"
rm -rf "$d"
