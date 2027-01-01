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
#   5. A restart as Save and restart does it, from a run with Qt WebEngine's
#      page open (--restart-test: that run's quit restarts OST, once): the
#      new run begins with the first one's descriptors, not with those Qt and
#      Chromium opened in between (desktop/src/restart_fds.rs), and opens its
#      page.
#   6. A session bus that takes connections and never answers (TASK-1349,
#      silent_bus.rs), as a signed-in start on a desktop meets it: Qt on a
#      screen (Xvfb), PipeWire's realtime module (where it is installed) and
#      the keyring each wait for that bus for good. OST's own window (its
#      real Main.qml), with no restart; and no wait for the bus at the end.
#      Without Xvfb this one isn't run, which CI doesn't accept.
# Every OST here is started with descriptor 9 open: it stays so over both
# kinds of restart, as the AppImage's runtime needs of its own.
#
#   sh tools/ci/audio-start-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
pid=""
bus=""
screen=""
link='https://teams.microsoft.com/l/meetup-join/19%3ameeting_audiostart%40thread.v2/0'
link2='https://teams.microsoft.com/l/meetup-join/19%3ameeting_handedover%40thread.v2/0'
fail() { echo "error: $1" >&2; cat "$d/out" >&2; [ -n "$pid" ] && kill -KILL "$pid" 2>/dev/null; [ -n "$bus" ] && kill "$bus"; [ -n "$screen" ] && kill "$screen"; rm -rf "$d"; exit 1; }
start() {
  rm -rf "${d:?}/home"; mkdir -p "$d/home"; mkdir -m 700 "$d/home/run"
  [ -z "${config:-}" ] || { mkdir -p "$d/home/config/teams-cli"; echo "$config" > "$d/home/config/teams-cli/config.toml"; }
  # shellcheck disable=SC2086 # $start_env: VAR=value words, or none
  env ${start_env:-} HOME="$d/home" XDG_RUNTIME_DIR="$d/home/run" XDG_CONFIG_HOME="$d/home/config" XDG_STATE_HOME="$d/home/state" \
    XDG_CACHE_HOME="$d/home/cache" XDG_DATA_HOME="$d/home/data" BROWSER=/bin/true RUST_LOG=info \
    QT_QPA_PLATFORM="${platform:-offscreen}" QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    "$bin" "$@" > "$d/out" 2>&1 9< /dev/null &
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
case " $fds2 " in *" 9 "*) ;; *) fail "1: descriptor 9, open when OST was started, isn't in its restart ($fds2)" ;; esac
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

# 5. Save and restart's restart: the descriptors the first run began with.
t=5
start --quit-signal-test --audio-start-stall-test=99 --restart-test
waitfor 'check-web: staying' "its page opened"
kill -TERM "$pid"
i=0
until [ "$(count 'check-web: staying')" = 2 ]; do
  kill -0 "$pid" 2>/dev/null || fail "5: ost-desktop ended instead of restarting"
  i=$((i + 1)); [ $i -lt 240 ] || fail "5: no page in the restarted OST after 120 s"
  sleep 0.5
done
[ "$(count 'audio-start-test: attempt 1, fds')" = 2 ] || fail "5: not exactly one restart"
fds1=$(grep 'audio-start-test: attempt 1, fds' "$d/out" | sed -n '1s/.*fds at start: \(.*\), marker.*/\1/p')
fds2=$(grep 'audio-start-test: attempt 1, fds' "$d/out" | sed -n '2s/.*fds at start: \(.*\), marker.*/\1/p')
[ -n "$fds1" ] || fail "5: the first run's descriptors not read"
[ "$fds1" = "$fds2" ] || fail "5: the restarted OST began with descriptors $fds2, the first run with $fds1"
quit 5
echo "5: Save and restart's restart: one, with the first run's descriptors only ($fds2), its page opened"

# 6. A session bus that never answers: OST's window, without a restart.
t=6
if ! command -v Xvfb > /dev/null; then
  [ -z "${CI:-}" ] || fail "6: no Xvfb"
  echo "6: NOT RUN: no Xvfb"
  rm -rf "$d"; exit 0
fi
Xvfb -displayfd 3 -screen 0 1280x800x24 -nolisten tcp 3> "$d/display" > "$d/xvfb.out" 2>&1 &
screen=$!
until [ -s "$d/display" ]; do kill -0 "$screen" || fail "6: no Xvfb: $(cat "$d/xvfb.out")"; sleep 0.1; done
python3 "$(dirname "$0")/../../desktop/packaging/stand_in_bus.py" "$d/silent-bus" silent &
bus=$!
until [ -S "$d/silent-bus" ]; do kill -0 "$bus" || fail "6: no stand-in bus"; sleep 0.1; done
: > "$d/commands"
start_env="DISPLAY=:$(cat "$d/display") XDG_CURRENT_DESKTOP=GNOME DBUS_SESSION_BUS_ADDRESS=unix:path=$d/silent-bus"
platform=xcb
config='tokens_in_keyring = true'
begun=$(date +%s)
start "--rc-commands=$d/commands"
start_env=; platform=; config=
waitfor 'RC state' "its window's page was there"
took=$(($(date +%s) - begun))
grep -q "session bus: it takes connections and doesn't answer" "$d/out" || fail "6: OST didn't notice the silent bus"
grep -q "the keyring didn't open in" "$d/out" || fail "6: the sign-in's load didn't get to the keyring"
[ "$(count 'audio device list not back')" = 0 ] || fail "6: the audio devices kept the start waiting"
quit 6
kill "$bus" "$screen"
echo "6: a session bus that never answers: OST's window on a screen after $took s, signed in, no restart"
rm -rf "$d"
