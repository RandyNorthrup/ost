#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# The audio start guard (TASK-1202, desktop/src/audio_start.rs): Qt's first
# audio device list, made before the window's load, may take 8 s; then the
# first start starts OST again once (the same arguments, nothing of the first
# start's left open), and the second waits, telling the desktop once, and
# goes on when the list is back. A quit signal stops both.
# A test-harness OST's --audio-start-stall-test=<attempts>[,<seconds>] makes
# those attempts stall that long before the list.
#   1. Attempt 1 stalls (120 s): one restart at 8 s, attempt 2 with the same
#      arguments (a Teams link and --autostart among them), the same open
#      descriptors as attempt 1 began with, the marker gone from its
#      environment; then the window (--quit-signal-test's page). It listens
#      for other launches as a plain start does (--single-instance-test):
#      during the stall one hands over a Teams link and another asks for the
#      window ("activate", to this hidden --autostart start); attempt 2 has
#      both, once each (Codex on #1070). Its restart waits until both
#      lines are there (--audio-start-await-lines=2), however slowly the
#      launches start.
#   2. Attempts 1 and 2 stall (20 s): one restart, the desktop told once,
#      never a third start; the window once attempt 2's stall ends. The
#      start is a refused sign-in's restart (TASK-1188's OST_RESTART_REASON,
#      its window shown): attempt 2 still is, the whole value, and neither
#      keeps it in its environment.
#   3. SIGTERM during attempt 1's stall (60 s): no restart; OST ends by the
#      signal (the stuck-quit guard, 10 s).
#   4. SIGTERM after attempt 1's guard chose to start again but before the
#      exec (held 4 s there, --audio-start-exec-hold-test, as a slow drain
#      of the instance socket would): no attempt 2, the desktop not told; OST
#      ends by the signal (Codex on #1070).
#
#   sh tools/ci/audio-start-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
pid=""
link='https://teams.microsoft.com/l/meetup-join/19%3ameeting_audiostart%40thread.v2/0'
link2='https://teams.microsoft.com/l/meetup-join/19%3ameeting_handedover%40thread.v2/0'
fail() { echo "error: $1" >&2; cat "$d/out" >&2; [ -n "$pid" ] && kill -KILL "$pid" 2>/dev/null; rm -rf "$d"; exit 1; }
start() {
  rm -rf "${d:?}/home"; mkdir -p "$d/home"; mkdir -m 700 "$d/home/run"
  # shellcheck disable=SC2086 # $start_env: VAR=value words, or none
  env ${start_env:-} HOME="$d/home" XDG_RUNTIME_DIR="$d/home/run" XDG_CONFIG_HOME="$d/home/config" XDG_STATE_HOME="$d/home/state" \
    XDG_CACHE_HOME="$d/home/cache" XDG_DATA_HOME="$d/home/data" BROWSER=/bin/true RUST_LOG=info \
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    "$bin" "$@" > "$d/out" 2>&1 &
  pid=$!
}
waitfor() {  # waitfor <text> <what> [s]; a second restart meanwhile fails test $t at once
  i=0
  until grep -q "$1" "$d/out"; do
    [ "$(count 'starting OST again')" -le 1 ] || fail "$t: not exactly one restart"
    kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended before $2"
    i=$((i + 1)); [ $i -lt $((${3:-120} * 2)) ] || fail "not $2 after ${3:-120} s"
    sleep 0.5
  done
}
count() { grep -c "$1" "$d/out"; }
launch() {  # launch [args]: another launch, in the same environment; it must hand over and end at once
  env HOME="$d/home" XDG_RUNTIME_DIR="$d/home/run" XDG_CONFIG_HOME="$d/home/config" XDG_STATE_HOME="$d/home/state" \
    XDG_CACHE_HOME="$d/home/cache" XDG_DATA_HOME="$d/home/data" BROWSER=/bin/true RUST_LOG=info \
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    timeout -s KILL 60 "$bin" "$@" > "$d/launch.out" 2>&1 || { cat "$d/launch.out" >&2; fail "$t: another launch ($*) didn't hand over"; }
}
quit() {  # quit <what>: SIGTERM, a normal end
  kill -TERM "$pid"
  i=0
  while kill -0 "$pid" 2>/dev/null; do
    i=$((i + 1)); [ $i -lt 120 ] || fail "$1: still running 60 s after SIGTERM"
    sleep 0.5
  done
  wait "$pid"; status=$?
  [ "$status" = 0 ] || fail "$1: exited $status after SIGTERM, not 0"
}
line() { grep -m1 "audio-start-test: attempt $1, fds" "$d/out"; }

# 1. Attempt 1 stalls: one restart, the same arguments and descriptors.
t=1
start --quit-signal-test --audio-start-stall-test=1,120 --single-instance-test --audio-start-await-lines=2 --autostart "$link"
waitfor 'audio-start-test: attempt 1 stalls' "attempt 1 stalled" 60
launch "$link2"
launch
waitfor 'check-web: staying' "its page opened"
[ "$(count 'starting OST again (attempt 2)')" = 1 ] || fail "1: not exactly one restart"
one=$(line 1) || fail "1: no attempt 1 line"
two=$(line 2) || fail "1: no attempt 2 line"
echo "$two" | grep -q 'marker in environment: no' || fail "1: the marker still in attempt 2's environment"
grep -q 'attempt 2, account restart: none, handed-over variable in environment: no, account mark in environment: no' "$d/out" \
  || fail "1: attempt 2 took the account restart's mark or kept the handed-over variable"
echo "$two" | grep -qF "$link" || fail "1: the link didn't survive the restart"
echo "$two" | grep -q '"--autostart"' || fail "1: --autostart didn't survive the restart"
fds1=$(echo "$one" | sed 's/.*fds at start: \(.*\), marker.*/\1/')
fds2=$(echo "$two" | sed 's/.*fds at start: \(.*\), marker.*/\1/')
[ "$fds1" = "$fds2" ] || fail "1: attempt 2 began with descriptors $fds2, attempt 1 with $fds1"
grep -q 'audio-start-test: attempt 2 stalls' "$d/out" && fail "1: attempt 2 stalled"
grep -q 'audio-start-test: only [0-9]* of 2 launch line' "$d/out" && fail "1: the restart didn't see both launches' lines within 60 s"
[ "$(count 'audio-start-test: handed over before the restart: link$')" = 1 ] || fail "1: the link handed over during the stall didn't reach attempt 2 once"
[ "$(count 'audio-start-test: handed over before the restart: activate$')" = 1 ] || fail "1: the window asked for during the stall didn't reach attempt 2 once"
quit 1
echo "1: one restart after the stall, the same arguments and descriptors ($fds1), the marker gone, both launches handed over once, the window"

# 2. Attempts 1 and 2 stall: one restart, the desktop told once, the window after.
t=2
start_env=OST_RESTART_REASON=needs-user:shown
start --quit-signal-test --audio-start-stall-test=1+2,20
start_env=
waitfor 'check-web: staying' "its page opened"
for n in 1 2; do
  grep -q "attempt $n, account restart: needs-user:shown, handed-over variable in environment: no, account mark in environment: no" "$d/out" \
    || fail "2: attempt $n isn't the refused sign-in's restart, or kept its mark in the environment"
done
[ "$(count 'starting OST again')" = 1 ] || fail "2: not exactly one restart"
[ "$(count 'told the desktop OST waits for the sound service')" = 1 ] || fail "2: the desktop not told exactly once"
grep -q 'attempt 3' "$d/out" && fail "2: a third attempt"
grep -q 'audio start: Qt.s audio devices ready in [0-9]* ms (attempt 2' "$d/out" || fail "2: attempt 2's list never back"
quit 2
echo "2: one restart, the desktop told once, the window after attempt 2's stall; both the refused sign-in's restart"

# 3. SIGTERM during the stall: no restart, ended by the signal.
t=3
start --audio-start-stall-test=1,60
waitfor 'audio-start-test: attempt 1 stalls' "attempt 1 stalled" 60
sleep 3
kill -TERM "$pid"
i=0
while kill -0 "$pid" 2>/dev/null; do
  i=$((i + 1)); [ $i -lt 40 ] || fail "3: still running 20 s after SIGTERM"
  sleep 0.5
done
wait "$pid"; status=$?
[ "$status" = 143 ] || fail "3: exited $status after SIGTERM, not 143"
grep -q 'starting OST again' "$d/out" && fail "3: a restart after SIGTERM"
echo "3: SIGTERM during the stall: no restart, ended by the signal (143)"

# 4. SIGTERM after the guard chose to start again, before the exec (as during
# the instance socket's drain): no second start, ended by the signal.
t=4
start --audio-start-stall-test=1,60 --audio-start-exec-hold-test=4
waitfor 'audio-start-test: attempt 1 holds 4 s before the exec' "attempt 1's restart held" 60
kill -TERM "$pid"
i=0
while kill -0 "$pid" 2>/dev/null; do
  grep -q 'audio-start-test: attempt 2' "$d/out" && fail "4: started again after SIGTERM"
  i=$((i + 1)); [ $i -lt 40 ] || fail "4: still running 20 s after SIGTERM"
  sleep 0.5
done
wait "$pid"; status=$?
grep -q 'audio-start-test: attempt 2' "$d/out" && fail "4: started again after SIGTERM"
[ "$status" = 143 ] || fail "4: exited $status after SIGTERM, not 143"
[ "$(count 'audio-start-test: attempt 1, fds')" = 1 ] || fail "4: not exactly one attempt 1"
grep -q 'a quit signal came before starting again' "$d/out" || fail "4: no line saying the quit stopped the restart"
grep -q 'told the desktop OST waits' "$d/out" && fail "4: the desktop told after SIGTERM"
echo "4: SIGTERM before the exec: no second start, nothing told, ended by the signal (143)"
rm -rf "$d"
