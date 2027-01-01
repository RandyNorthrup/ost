#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Check that a damaged install whose Main.qml doesn't load quits and says why
# (TASK-1137), instead of running on with no window and taking every later
# launch (test-installed-app.sh runs it on the installed package):
#
#   sh desktop/packaging/test-load-failure.sh [ost-desktop]
#
# For a build as the release packages are: without the test harness, and with
# the system's Qt (one with its own Qt ignores QML_IMPORT_PATH). The damage: a
# QtQuick.Dialogs, which Main.qml imports, found before the installed one, that
# needs a module that isn't there, as in a half-finished install. No window and
# never signed in: nothing reaches the network.
#
# - a start quits by itself with status 7;
# - OST's log (not only stderr) has Main.qml and Qt's error;
# - the single-instance socket is gone, and a second start tries by itself
#   (status 7 and its own log line; handing over would be status 0);
# - so does a start whose QtQuick.Dialogs is there and has a FileDialog.qml that
#   is cut off. Qt 6.12's QML loader crashes on that by itself (TASK-1414):
#   accepted only while Qt alone, without OST, crashes here too (qt_crashes);
# - so do a start with the session (--autostart) and one with a Teams link;
# - (these two need python3) the desktop is told, with the log's place, and
#   the notification outlives OST, however slowly the server answers;
# - with a session bus that never answers, OST gets to its window's load
#   without a stop on the way (PipeWire's clients would wait for that bus with
#   no limit: silent_bus.rs, TASK-1349), still quits, and a start made while it
#   waits for the bus at the end runs by itself.
set -eu
bin=$(command -v "${1:-ost-desktop}") || { echo "::error::no ${1:-ost-desktop}"; exit 1; }
T=$(mktemp -d)
bus=""
# shellcheck disable=SC2086 # $bus: process ids, or none
trap '[ -z "$bus" ] || kill $bus 2>/dev/null || true; rm -rf "$T"' EXIT
mkdir -m 700 "$T/run"
mkdir -p "$T/qml/QtQuick/Dialogs"
needs_another() { printf 'module QtQuick.Dialogs\nimport QtQuick.NotThere\n' > "$T/qml/QtQuick/Dialogs/qmldir"; }
needs_another
link='https://teams.microsoft.com/l/meetup-join/19%3ameeting_loadfailure%40thread.v2/0'
address="unix:path=$T/no-bus"
# (A start that works as it should ends by itself long before.)
limit=${OST_LOAD_SECONDS:-120}

fail() {
  echo "::error::$1" >&2
  for f in "$T"/*.out "$T/state/ost/ost-desktop.log"; do
    [ -f "$f" ] && { echo "== $f" >&2; tail -n 30 "$f" >&2; }
  done
  exit 1
}
ost() {  # ost <name> [args]: a start; its output in <name>.out, its status in <name>.status
  name=$1; shift
  rc=0
  env -u DISPLAY -u WAYLAND_DISPLAY HOME="$T" XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" \
    XDG_STATE_HOME="$T/state" XDG_CACHE_HOME="$T/cache" XDG_DATA_HOME="$T/data" BROWSER=/bin/true \
    OST_NO_KEYRING=1 DBUS_SESSION_BUS_ADDRESS="$address" QML_IMPORT_PATH="$T/qml" \
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
    timeout -k 5 "$limit" "$bin" "$@" > "$T/$name.out" 2>&1 || rc=$?
  echo "$rc" > "$T/$name.status"
}
quit_with_7() {  # quit_with_7 <name> <what>
  rc=$(cat "$T/$1.status")
  # (124: stopped at the limit; 137: killed 5 s later, as it didn't stop.)
  case $rc in
    124 | 137) fail "$2: still running after $limit s with a Main.qml that doesn't load" ;;
  esac
  [ "$rc" = 7 ] || fail "$2: exit $rc, not 7"
  grep -q "Main.qml didn't load" "$T/$1.out" || fail "$2: quit without saying Main.qml didn't load"
}

# Whether this Qt's QML loader crashes without OST on what the cut-off file is:
# a file that uses another file's inline component and a type that doesn't load.
# Qt's own qml tool loads one; each half alone has to end as it should, or the
# tool says nothing about Qt.
qt_crashes() {
  qml=$(command -v qml6 || command -v qml-qt6) || for qml in /usr/lib64/qt6/bin/qml /usr/lib/qt6/bin/qml \
    "/usr/lib/$(uname -m)-linux-gnu/qt6/bin/qml" ""; do [ ! -x "$qml" ] || break; done
  [ -n "$qml" ] || { echo "== no qml tool to ask Qt alone"; return 1; }
  mkdir -p "$T/alone"
  printf 'import QtQuick\nItem {\n    component Knob: Rectangle {}\n}\n' > "$T/alone/Parts.qml"
  printf 'import QtQuick\nItem {\n' > "$T/alone/CutOff.qml"
  printf 'import QtQuick\nItem {\n    Parts.Knob {}\n    Component.onCompleted: Qt.exit(5)\n}\n' > "$T/alone/good.qml"
  printf 'import QtQuick\nItem {\n    CutOff {}\n}\n' > "$T/alone/bad.qml"
  printf 'import QtQuick\nItem {\n    Parts.Knob {}\n    CutOff {}\n}\n' > "$T/alone/both.qml"
  alone=""
  for f in good bad both; do
    rc=0
    env HOME="$T" QML_DISABLE_DISK_CACHE=1 QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software \
      timeout -k 5 60 "$qml" "$T/alone/$f.qml" > /dev/null 2>&1 || rc=$?
    alone="$alone $rc"
  done
  echo "== Qt alone ($qml): inline component, cut-off file, both: exit$alone"
  [ "$alone" = " 5 2 139" ]
}

ost first
quit_with_7 first "a start"
line=$(grep "Main.qml didn't load" "$T/state/ost/ost-desktop.log") || fail "OST's log doesn't name Main.qml"
case $line in
  *'module "QtQuick.NotThere" is not installed'*) ;;
  *) fail "OST's log has no Qt error for Main.qml: $line" ;;
esac
[ -z "$(find "$T/run" -type s)" ] || fail "the single-instance socket is still there"
echo "== a damaged install: exit 7, logged: $line"

printf 'module QtQuick.Dialogs\nFileDialog 6.0 FileDialog.qml\n' > "$T/qml/QtQuick/Dialogs/qmldir"
printf 'import QtQuick\nItem {\n' > "$T/qml/QtQuick/Dialogs/FileDialog.qml"
ost cut-off
if [ "$(cat "$T/cut-off.status")" = 139 ] && qt_crashes; then
  echo "::warning::a start with a cut-off QML file: Qt crashed, as it does here without OST (TASK-1414)"
  find "$T/run" -type s -delete  # (what the crash left there)
else
  quit_with_7 cut-off "a start with a cut-off QML file"
  grep -q "Main.qml didn't load.*Dialogs/FileDialog.qml:3:1: Expected token" "$T/cut-off.out" ||
    fail "a start with a cut-off QML file: no Qt error for it"
  echo "== a cut-off QML file: exit 7, with Qt's error"
fi
rm "$T/qml/QtQuick/Dialogs/FileDialog.qml"
needs_another

ost second
quit_with_7 second "a second start"
ost autostart --autostart
quit_with_7 autostart "a start with the session"
ost link "$link"
quit_with_7 link "a start with a Teams link"
echo "== a second start, one with the session and one with a Teams link: each by itself, exit 7"

command -v python3 >/dev/null || { echo "== no python3: the notification isn't checked"; exit 0; }
start_bus() {  # start_bus <name> <mode> [log]: the session bus from now on
  python3 "$(dirname "$0")/stand_in_bus.py" "$T/$1" "$2" ${3:+"$3"} &
  bus="$bus $!"
  until [ -S "$T/$1" ]; do kill -0 $! || fail "no stand-in bus"; sleep 0.1; done
  address="unix:path=$T/$1"
}

: > "$T/notified"  # (there to read when nothing came, too)
start_bus bus server "$T/notified"
ost told
quit_with_7 told "a start with a notification server"
# (The server's own thread writes "answered", maybe just after OST ended. One
# OST didn't wait for fails to send it, and never writes it.)
n=0
until grep -qx answered "$T/notified" || [ "$n" = 50 ]; do n=$((n + 1)); sleep 0.1; done
[ "$(cat "$T/notified")" = "Notify OST | OST could not start: part of its installation is missing or damaged. Reinstall OST. / Log: $T/state/ost/ost-desktop.log
answered" ] || { cat "$T/notified" >&2; fail "not the one notification, answered before OST ended and left there"; }
echo "== the desktop is told, once, and the notification stays"

# What the "waiting" start wrote once its window hadn't loaded: a notification
# that failed before that isn't the one about the damaged install.
after_load() { sed -n "/Main.qml didn't load/,\$p" "$T/waiting.out"; }
start_bus silent-bus silent
ost waiting &
waiting=$!
until grep -q "Main.qml didn't load" "$T/waiting.out" 2>/dev/null && [ -z "$(find "$T/run" -type s)" ]; do
  kill -0 "$waiting" 2>/dev/null || break
  sleep 0.1
done
[ -n "$(after_load)" ] || fail "a start whose session bus never answers: it never got to its window's load"
grep -q "session bus: it takes connections and doesn't answer" "$T/waiting.out" || fail "a start whose session bus never answers: OST didn't notice"
if grep -q "audio device list not back" "$T/waiting.out"; then
  fail "a start whose session bus never answers: the audio devices kept it waiting"
fi
if after_load | grep -q "notification failed"; then
  fail "a start whose session bus never answers: kept the single-instance socket while it waited"
fi
# (With no bus to ask: the silent one would keep it until the other is gone.)
address="unix:path=$T/no-bus"
ost meanwhile
wait "$waiting"
quit_with_7 waiting "a start whose session bus never answers"
after_load | grep -q "notification failed: no answer" || fail "a start whose session bus never answers: it didn't wait for that bus"
quit_with_7 meanwhile "a start made while the one before was quitting"
echo "== a session bus that never answers: exit 7, and a start made meanwhile by itself"
