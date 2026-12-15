#!/bin/bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# fidokey.sh start [--touch auto|manual] [--state FILE] [--transport auto|usbip|uhid] | stop | ctl <command> | status
#            selftest [--transport usbip|uhid]
# The virtual FIDO2 key (fidokey.py) for this user: start attaches it (sudo, USB/IP) and gives this
# user its /dev/hidrawN; stop unplugs it. Only one key at a time. Default state:
# ~/.local/state/ost-fidokey/state.json (its credentials and PIN persist across starts).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
dir=${XDG_STATE_HOME:-$HOME/.local/state}/ost-fidokey
ctl=/run/ost-fidokey/ctl.sock
mkdir -p "$dir"; chmod 700 "$dir"

start() {
  local state=$dir/state.json touch=auto transport=auto
  while [ $# -gt 0 ]; do case $1 in --state) state=$2; shift 2;; --touch) touch=$2; shift 2;; --transport) transport=$2; shift 2;; *) shift;; esac; done
  if [ -S "$ctl" ] && python3 -I "$here/fidokey.py" ctl status >/dev/null 2>&1; then echo "fidokey: a key is already plugged in"; python3 -I "$here/fidokey.py" ctl status; return 0; fi
  sudo -n true 2>/dev/null || { echo "fidokey: needs passwordless sudo (it attaches a USB device)" >&2; exit 3; }
  setsid sudo -n python3 -I "$here/fidokey.py" serve --state "$state" --owner "$(id -un)" --touch "$touch" --transport "$transport" >"$dir/serve.log" 2>&1 < /dev/null &
  local _; for _ in $(seq 100); do [ -S "$ctl" ] && grep -q hidraw "$dir/serve.log" && break; sleep 0.1; done
  grep hidraw "$dir/serve.log" || { cat "$dir/serve.log" >&2; exit 1; }
}

case ${1:-status} in
  start) shift; start "$@";;
  stop) [ -S "$ctl" ] && python3 -I "$here/fidokey.py" ctl stop || echo "fidokey: not running";;
  ctl) shift; python3 -I "$here/fidokey.py" ctl "$@";;
  status) [ -S "$ctl" ] && python3 -I "$here/fidokey.py" ctl status || echo '{"ok": false, "error": "not running"}';;
  selftest)
    # (refuse before arming the trap, so a refused self-test never unplugs someone else's key)
    if [ -S "$ctl" ] && python3 -I "$here/fidokey.py" ctl status >/dev/null 2>&1; then
      echo "fidokey: a key is plugged in; stop it first" >&2; exit 3
    fi
    st=$(mktemp -d); trap 'python3 -I "$here/fidokey.py" ctl stop >/dev/null 2>&1 || true; rm -rf "$st"' EXIT
    start --state "$st/state.json" "${@:2}" >/dev/null
    python3 -I "$here/fidokey-selftest.py" "$here/fidokey.py";;
  *) sed -n '4,7p' "$0"; exit 2;;
esac
