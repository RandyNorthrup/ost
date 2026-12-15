#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# ostcast.sh enable|disable|status|selftest: the test ScreenCast portal backend (ostcast.py) on a
# machine whose compositor has none (WSLg: xdg-desktop-portal there loads no backend, so screen
# sharing has no portal at all). Disabled by default; enable it around a screen-share test and
# disable it after (selftest does both).
#
#   enable [--pattern smpte|ball|file:PATH] [--size WxH]
#       installs the .portal file (sudo), a D-Bus service file and a portals.conf entry for
#       ScreenCast only, restarts xdg-desktop-portal, and checks that exactly ScreenCast was added
#       to what the portal offers (anything else changed: it reverts and fails)
#   disable   removes all three, restarts xdg-desktop-portal, checks ScreenCast is gone again
#   selftest  enable, the portal flow as an app runs it (session, sources, start with a restore
#             token, OpenPipeWireRemote, frames), disable
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
conf=$HOME/.config/xdg-desktop-portal/portals.conf
svc=$HOME/.local/share/dbus-1/services/org.freedesktop.impl.portal.desktop.ostcast.service
portal=/usr/share/xdg-desktop-portal/portals/ostcast.portal
mark="# ostcast.sh (OST testinfra): ScreenCast only; ostcast.sh disable removes this file"

ifaces() {
  gdbus introspect --session -d org.freedesktop.portal.Desktop -o /org/freedesktop/portal/desktop 2>/dev/null |
    grep -o "interface org.freedesktop.portal.[A-Za-z]*" | sed 's/interface org.freedesktop.portal.//' | sort | tr '\n' ' '
}
reload_bus() { gdbus call --session -d org.freedesktop.DBus -o /org/freedesktop/DBus -m org.freedesktop.DBus.ReloadConfig >/dev/null; }
restart_portal() {
  systemctl --user restart xdg-desktop-portal
  local _; for _ in $(seq 30); do [ -n "$(ifaces)" ] && return 0; sleep 0.2; done
  echo "ostcast: xdg-desktop-portal did not come back" >&2; return 1
}
enabled() { [ -f "$conf" ] && head -1 "$conf" | grep -q -F "$mark"; }
backend_pid() {
  gdbus call --session -d org.freedesktop.DBus -o /org/freedesktop/DBus -m org.freedesktop.DBus.GetConnectionUnixProcessID \
    org.freedesktop.impl.portal.desktop.ostcast 2>/dev/null | sed -n 's/.*uint32 \([0-9]*\).*/\1/p' || true
}

enable() {
  local extra=("$@")
  if enabled; then echo "ostcast: already enabled"; return 0; fi
  [ -e "$conf" ] && { echo "ostcast: $conf exists and isn't ours; not touching it" >&2; exit 3; }
  local before after; before=$(ifaces)
  mkdir -p "$(dirname "$svc")" "$(dirname "$conf")"
  printf '[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.ostcast\nExec=/usr/bin/python3 -I %s/ostcast.py serve %s\n' "$here" "${extra[*]}" > "$svc"
  printf '[portal]\nDBusName=org.freedesktop.impl.portal.desktop.ostcast\nInterfaces=org.freedesktop.impl.portal.ScreenCast;\n' | sudo tee "$portal" >/dev/null
  printf '%s\n[preferred]\norg.freedesktop.impl.portal.ScreenCast=ostcast\n' "$mark" > "$conf"
  reload_bus; restart_portal
  after=$(ifaces)
  # ($before is a space-separated list of interface names: split on purpose)
  local want
  # shellcheck disable=SC2086
  want=$(printf '%s\n' $before ScreenCast | sort -u | tr '\n' ' ')
  if [ "$after" != "$want" ]; then
    echo "ostcast: the portal changed more than ScreenCast (before: $before; after: $after); reverting" >&2
    disable >/dev/null; exit 1
  fi
  echo "ostcast: enabled (portal now offers: $after)"
}

disable() {
  local p; p=$(backend_pid)
  if [ -n "$p" ] && [ "$(ps -o args= -p "$p" 2>/dev/null | grep -c ostcast.py)" = 1 ]; then
    # (SIGTERM: the backend ends its sessions and their test-pattern producers, then exits)
    kill "$p"
    local _; for _ in $(seq 50); do kill -0 "$p" 2>/dev/null || break; sleep 0.1; done
  fi
  enabled && rm -f "$conf"
  rmdir "$(dirname "$conf")" 2>/dev/null || true
  rm -f "$svc"
  [ -e "$portal" ] && sudo rm -f "$portal"
  reload_bus; restart_portal
  if ifaces | grep -q ScreenCast; then echo "ostcast: ScreenCast still offered after disable" >&2; exit 1; fi
  echo "ostcast: disabled (portal offers: $(ifaces))"
}

case ${1:-status} in
  enable) shift; enable "$@";;
  disable) disable;;
  status) echo "ostcast: $(enabled && echo enabled || echo disabled); portal offers: $(ifaces); backend pid: $(backend_pid)";;
  selftest)
    was=0; enabled && was=1
    [ $was = 1 ] || enable
    out=$(mktemp); rc=0
    timeout 90 python3 -I "$here/ostcast.py" client --frames 10 "$out" || rc=$?
    rm -f "$out"
    [ $was = 1 ] || disable
    if [ "$rc" = 0 ]; then echo "SELFTEST PASS (ostcast)"; else echo "SELFTEST FAIL (ostcast)"; exit 1; fi;;
  *) sed -n '4,16p' "$0"; exit 2;;
esac
