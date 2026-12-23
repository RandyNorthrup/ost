#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# fixtures.sh: the device fixtures OST's device tests run against (docs/testing/coverage.md,
# "Device fixtures"), private to one directory so they never touch a desktop session's own:
#
#   tools/coverage/fixtures.sh start <dir>   start them; prints `export …` lines to eval
#   tools/coverage/fixtures.sh stop <dir>    stop them and remove <dir>
#
# - a D-Bus session bus (<dir>/run/bus);
# - a PipeWire server and WirePlumber (the session manager, which links a stream to the
#   node it targets), their sockets in <dir>/run. WirePlumber runs without its device
#   monitors (ALSA, Bluetooth, V4L2, libcamera): on a machine with a sound card, a second
#   WirePlumber with the ALSA monitor opens the real card and applies its own state to it
#   (with an empty state directory, unmuting the speakers). `start` fails if a real
#   device shows up anyway, and `stop` fails if the real cards' mute switches (amixer)
#   changed while the fixtures ran;
# - a camera: a PipeWire videotestsrc node with media.role=Camera, node.name
#   ost-fixture-camera ($OST_FIXTURE_CAMERA_NODE);
# - the desktop portal's Camera interface on that bus (mock_portal.py): access
#   granted, and a PipeWire remote to the server above; and its host app registry
#   (org.freedesktop.host.portal.Registry), which takes OST's app ID once per
#   connection. With OST_MOCK_PORTAL_REQUIRE_REGISTRATION=1 set for `start`, the
#   Camera calls are refused until the connection has registered.
# - a desktop keyring (mock_secret_service.py): the Secret Service on that bus, its
#   lock, unlock prompt, lost entries and failures set by the tests through its
#   org.ost.MockSecrets interface.
#
# The tests that need them are #[ignore]d with the reason "needs the device fixtures"
# unless built with --cfg ost_coverage (the Coverage workflow, which starts the fixtures
# first). To run them anywhere:
#
#   eval "$(tools/coverage/fixtures.sh start /tmp/ost-fixtures)"
#   cargo test --features video --lib fixture_tests -- --include-ignored
#   tools/coverage/fixtures.sh stop /tmp/ost-fixtures
#
# Needs: dbus-daemon, pipewire, wireplumber, pw-cli, SPA's videotestsrc plugin and
# Python's D-Bus, GLib and cryptography bindings (Ubuntu: dbus-daemon pipewire
# pipewire-bin wireplumber libspa-0.2-modules python3-dbus python3-gi
# python3-cryptography).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
usage() { echo "usage: $0 start|stop <dir>" >&2; exit 2; }
[ $# -eq 2 ] || usage
cmd=$1 dir=$2
CAMERA_NODE=ost-fixture-camera

# wait_for <seconds> <what> <command…>: retry the command until it succeeds.
wait_for() {
  local secs=$1 what=$2; shift 2
  for _ in $(seq 1 $((secs * 10))); do
    if "$@" >/dev/null 2>&1; then return 0; fi
    sleep 0.1
  done
  echo "fixtures: $what didn't come up in ${secs}s (logs in $dir)" >&2
  return 1
}

start() {
  mkdir -p "$dir/run"
  chmod 700 "$dir/run"
  export XDG_RUNTIME_DIR="$dir/run"
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$dir/run/bus"
  # (PipeWire and WirePlumber read their configuration and state from these.)
  export XDG_CONFIG_HOME="$dir/config" XDG_STATE_HOME="$dir/state"
  mkdir -p "$XDG_CONFIG_HOME" "$XDG_STATE_HOME"

  # (private-bus.conf: no service directories, so nothing of the machine's
  # own, such as a real desktop portal, can start on this bus.)
  dbus-daemon --config-file="$here/private-bus.conf" --address="$DBUS_SESSION_BUS_ADDRESS" --nofork --nopidfile \
    >"$dir/dbus.log" 2>&1 &
  echo $! >"$dir/dbus.pid"
  wait_for 10 "the session bus" test -S "$dir/run/bus"

  pipewire >"$dir/pipewire.log" 2>&1 &
  echo $! >"$dir/pipewire.pid"
  wait_for 10 PipeWire pw-cli info 0

  # No device monitors: the fixtures' devices are the ones made below, never the machine's.
  mkdir -p "$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d"
  cat >"$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d/90-ost-fixtures.conf" <<'CONF'
wireplumber.profiles = {
  main = {
    hardware.audio = disabled
    hardware.bluetooth = disabled
    hardware.video-capture = disabled
    monitor.alsa = disabled
    monitor.alsa-midi = disabled
    monitor.bluez = disabled
    monitor.bluez-midi = disabled
    monitor.v4l2 = disabled
    monitor.libcamera = disabled
  }
}
CONF
  mutes >"$dir/mutes.before"
  wireplumber >"$dir/wireplumber.log" 2>&1 &
  echo $! >"$dir/wireplumber.pid"

  # The desktop portal's Camera interface (mock_portal.py), for code that
  # reaches the cameras through it (OST_CAMERA_PORTAL=1, as in the Flatpak).
  python3 -I "$here/mock_portal.py" >"$dir/portal.log" 2>&1 &
  echo $! >"$dir/portal.pid"
  wait_for 10 "the mock portal" python3 -I -c \
    "import dbus,sys; sys.exit(0 if dbus.SessionBus().name_has_owner('org.freedesktop.portal.Desktop') else 1)"

  # The desktop keyring (mock_secret_service.py), for the keyring's tests.
  python3 -I "$here/mock_secret_service.py" >"$dir/secrets.log" 2>&1 &
  echo $! >"$dir/secrets.pid"
  wait_for 10 "the mock Secret Service" python3 -I -c \
    "import dbus,sys; sys.exit(0 if dbus.SessionBus().name_has_owner('org.freedesktop.secrets') else 1)"

  # The camera: SPA's test pattern as a Video/Source node a camera list takes for a camera.
  pw-cli create-node adapter "{ factory.name=videotestsrc library.name=videotestsrc/libspa-videotestsrc node.name=$CAMERA_NODE node.description=\"OST fixture camera\" media.class=Video/Source media.role=Camera object.linger=true }" \
    >"$dir/camera.log" 2>&1
  wait_for 10 "the fixture camera" sh -c "pw-cli ls Node | grep -q 'node.name = \"$CAMERA_NODE\"'"
  if pw-cli ls Device | grep -E 'device\.api = "(alsa|bluez5|v4l2|libcamera)"' >&2; then
    echo "fixtures: WirePlumber opened the machine's own devices (above); stopping" >&2
    stop
    return 1
  fi

  cat <<EOF
export XDG_RUNTIME_DIR='$XDG_RUNTIME_DIR'
export DBUS_SESSION_BUS_ADDRESS='$DBUS_SESSION_BUS_ADDRESS'
export OST_FIXTURE_CAMERA_NODE='$CAMERA_NODE'
EOF
}

# mutes: each real sound card's playback switches, as amixer reads them from the card
# itself (nothing when there's no card or no amixer).
mutes() {
  if ! command -v amixer >/dev/null; then
    if ls -d /proc/asound/card[0-9]* >/dev/null 2>&1; then
      echo "fixtures: no amixer (alsa-utils), so the sound cards' mute switches aren't checked" >&2
    fi
    return 0
  fi
  local card
  for card in /proc/asound/card[0-9]*; do
    [ -d "$card" ] || continue
    { amixer -c "${card#/proc/asound/card}" scontents 2>/dev/null || true; } |
      awk -v c="${card##*/}" '/^Simple mixer control/ { name = $0 }
        /Playback.*\[(on|off)\]/ { ch = $0; sub(/:.*/, "", ch); sub(/^ +/, "", ch)
          match($0, /\[(on|off)\]/); print c ": " name ": " ch " " substr($0, RSTART, RLENGTH) }'
  done
}

stop() {
  for p in secrets portal wireplumber pipewire dbus; do
    if [ -f "$dir/$p.pid" ]; then kill "$(cat "$dir/$p.pid")" 2>/dev/null || true; fi
  done
  sleep 0.5
  local changed=0
  if [ -f "$dir/mutes.before" ]; then
    mutes >"$dir/mutes.after"
    if ! diff "$dir/mutes.before" "$dir/mutes.after" >&2; then
      echo "fixtures: a real sound card's mute switches changed while the fixtures ran (above)" >&2
      changed=1
    fi
  fi
  rm -rf "$dir"
  return $changed
}

case $cmd in
  start) start ;;
  stop) stop ;;
  *) usage ;;
esac
