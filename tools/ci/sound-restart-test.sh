#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# OST's own sounds over a restart of the sound server (TASK-1332): a ring and
# a notification's sound go to the speaker chosen by name, before PipeWire was
# stopped and started and after, without starting OST again. They used to go
# to the default speaker then: Qt's players aim at a speaker's number, and
# those change.
# A PipeWire of its own in a runtime folder of its own, with speakers that
# play into nothing: "ost_other", the default, and "ost_chosen", chosen in
# OST (--sound-device-test, a test-harness build; no account, offscreen). No
# real sound device is opened. What each of them plays is recorded and
# counted.
#   1. A ring: heard on ost_chosen, nothing on ost_other.
#   2. PipeWire and WirePlumber are ended and started again, with more nodes
#      before the speakers, so their numbers differ, and with a speaker more,
#      "ost_new" (plugged in since). The next notification's sound: on
#      ost_chosen only, to its end.
#   3. The next ring: on ost_chosen only. OST lists ost_new.
# (A ring that goes on over the restart: the engine's sounds_tests.rs.)
#
#   sh tools/ci/sound-restart-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
pid=""
servers=""
recorders=""
kill_all() { for p in $recorders $pid $servers; do kill -KILL "$p" 2>/dev/null; wait "$p" 2>/dev/null; done; }
fail() {
  echo "error: $1" >&2
  grep -aE 'SOUNDDEV|sound:|SOUND |BANNER|RINGER' "$d/out" | tail -n 60 >&2
  tail -n 10 "$d/pipewire.log" "$d/wireplumber.log" >&2
  kill_all; rm -rf "${d:?}"; exit 1
}
for p in pipewire wireplumber pw-cli pw-dump pw-record python3; do command -v "$p" > /dev/null || { echo "error: no $p" >&2; rm -rf "${d:?}"; exit 1; }; done
mkdir -m 700 "$d/run"
mkdir -p "$d/config/pipewire/pipewire.conf.d" "$d/config/wireplumber/wireplumber.conf.d" "$d/state" "$d/home"
# (No session bus: nothing there is asked for, and nothing started by it.)
export XDG_RUNTIME_DIR="$d/run" PIPEWIRE_RUNTIME_DIR="$d/run" DBUS_SESSION_BUS_ADDRESS="unix:path=$d/no-bus" PULSE_SERVER="unix:$d/no-pulse"
unset DISPLAY WAYLAND_DISPLAY
cat > "$d/config/wireplumber/wireplumber.conf.d/90-no-hardware.conf" <<'CONF'
wireplumber.profiles = {
  main = {
    monitor.alsa = disabled
    monitor.alsa-midi = disabled
    monitor.bluez = disabled
    monitor.bluez-midi = disabled
    monitor.v4l2 = disabled
    monitor.libcamera = disabled
  }
}
CONF
speaker() { echo "  { factory = adapter args = { factory.name = support.null-audio-sink node.name = \"$1\" node.description = \"$1\" media.class = Audio/Sink priority.session = $2 audio.position = [ FL FR ] monitor.channel-volumes = true } }"; }
nodes() { pw-cli ls Node 2>/dev/null | sed -n 's/.*node\.name = "\(.*\)"/\1/p' | sort | tr '\n' ' '; }
server() {  # server <nodes before the speakers> [a speaker more]: PipeWire and WirePlumber, back once the speakers are listed
  {
    echo 'context.objects = ['
    i=0
    while [ $i -lt "$1" ]; do i=$((i + 1)); echo "  { factory = adapter args = { factory.name = support.null-audio-sink node.name = \"pad_$i\" media.class = Audio/Source/Virtual audio.position = [ MONO ] } }"; done
    speaker ost_chosen 900
    speaker ost_other 2000
    [ $# -lt 2 ] || speaker "$2" 800
    echo ']'
  } > "$d/config/pipewire/pipewire.conf.d/90-speakers.conf"
  HOME="$d/home" XDG_CONFIG_HOME="$d/config" XDG_STATE_HOME="$d/state" pipewire >> "$d/pipewire.log" 2>&1 &
  servers=$!
  i=0
  until [ -S "$d/run/pipewire-0" ]; do i=$((i + 1)); [ $i -lt 100 ] || fail "PipeWire didn't start"; sleep 0.1; done
  HOME="$d/home" XDG_CONFIG_HOME="$d/config" XDG_STATE_HOME="$d/state" wireplumber >> "$d/wireplumber.log" 2>&1 &
  servers="$servers $!"
  i=0
  until nodes | grep -q 'ost_chosen.*ost_other' && pw-dump 2>/dev/null | grep -A3 '"default.audio.sink"' | grep -q ost_other; do
    i=$((i + 1)); [ $i -lt 100 ] || fail "the speakers didn't come, or ost_other isn't the default: $(nodes)"; sleep 0.1
  done
}
count() { grep -caE "SOUNDDEV .*Z $1( |\$)" "$d/out"; }
next() {  # next <text> [lines there before]: wait for the next SOUNDDEV line with it
  was=${2:-$(count "$1")}; i=0
  until [ "$(count "$1")" -gt "$was" ]; do
    kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended before its next '$1'"
    i=$((i + 1)); [ $i -lt "${limit:-300}" ] || fail "no '$1' line"
    sleep 0.1
  done
}
record() {  # record <name> <text>: what both speakers play from now until 3 s after the next SOUNDDEV line with that text
  recorders=""
  for s in ost_chosen ost_other; do
    pw-record --target "$s" -P '{ stream.capture.sink = true node.dont-reconnect = true }' --raw --format s16 --rate 16000 --channels 1 "$d/$1.$s" > /dev/null 2>> "$d/record.log" &
    recorders="$recorders $!"
  done
  next "$2"
  sleep 3
  for p in $recorders; do kill -TERM "$p" 2>/dev/null; done
  for p in $recorders; do wait "$p" 2>/dev/null; done
  recorders=""
}
loud() {  # loud <name> <speaker>: how many tenths of a second had sound
  python3 - "$d/$1.$2" <<'PY'
import sys
data = memoryview(open(sys.argv[1], "rb").read())
data = data[: len(data) // 2 * 2].cast("h")
parts = [data[i : i + 1600] for i in range(0, len(data), 1600)]
print(sum(1 for p in parts if max((abs(s) for s in p), default=0) > 100), "of", len(parts))
PY
}
heard() {  # heard <name> <what>: on ost_chosen, and nothing on ost_other
  chosen=$(loud "$1" ost_chosen); other=$(loud "$1" ost_other)
  echo "$2: tenths of a second with sound: $chosen on the chosen speaker, $other on the default one"
  [ "${chosen%% *}" -ge 5 ] || fail "$2: not heard on the chosen speaker ($chosen)"
  [ "${other##* }" -ge 5 ] || fail "$2: the default speaker wasn't recorded ($other)"
  [ "${other%% *}" = 0 ] || fail "$2: heard on the default speaker ($other)"
}
server 0
env HOME="$d/home" XDG_CONFIG_HOME="$d/home/config" XDG_STATE_HOME="$d/home/state" XDG_CACHE_HOME="$d/home/cache" XDG_DATA_HOME="$d/home/data" \
  BROWSER=/bin/true RUST_LOG=info NO_COLOR=1 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
  "$bin" --sound-device-test=ost_chosen,120 > "$d/out" 2>&1 &
pid=$!

limit=900 next sounds 0
sleep 2
record before ringing
heard before "1: a ring"

next silent
for p in $servers; do kill -TERM "$p"; done
for p in $servers; do wait "$p" 2>/dev/null; done
rm -f "$d/run/pipewire-0" "$d/run/pipewire-0.lock"
server 5 ost_new
next silent
record banner sounds
heard banner "2: a notification's sound after the restart"
sleep 0.5
record ring ringing
heard ring "3: a ring after the restart"
grep -a 'SOUNDDEV .*Z ringing ' "$d/out" | tail -n 1 | grep -q '"bannerEnded":true' || fail "3: the notification's sound didn't come to its end"
next pipewire
grep -a 'SOUNDDEV .*Z pipewire ' "$d/out" | tail -n 1 | grep -q '"ost_new"' || fail "3: OST doesn't list the speaker that came with the restart"
echo "3: OST lists the speaker that came with the restart"
kill_all
rm -rf "${d:?}"
