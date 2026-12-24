#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Tests for teams_desktop.sh's parts that need no test PC (TASK-1114): it refuses to run without
# TDHOST, and cdp-off's read-back says off, on or NOT READ BACK from what the PC printed (a missing
# marker, such as PowerShell's error text, is never "off").
set -u
TD="$(cd "$(dirname "$0")" && pwd)/teams_desktop.sh"
fails=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fails=$((fails + 1)); }

out=$(env -u TDHOST bash "$TD" dbg-verdict </dev/null 2>&1); rc=$?
if [ $rc -ne 0 ] && grep -q "set TDHOST" <<<"$out"; then ok "without TDHOST it refuses and names it"; else bad "without TDHOST: rc $rc, $out"; fi

verdict() { printf '%s\n' "$1" | TDHOST=nowhere bash "$TD" dbg-verdict; }
check() { # sample, wanted start of the verdict
  local got; got=$(verdict "$1")
  case "$got" in "$2"*) ok "'$(head -c 60 <<<"$1" | tr '\n' ' ')' -> $2" ;; *) bad "'$1' -> '$got', wanted $2" ;; esac
}
check $'ENV=[--remote-debugging-port=9644]\nPROCDBG=[3] PROCS=[9]' "on"
check $'ENV=[]\nPROCDBG=[0] PROCS=[9]' "off"
check $'ENV=[]\nPROCDBG=[2] PROCS=[9]' "on"
check $'GetEnvironmentVariable : Exception calling "GetEnvironmentVariable" with "1" argument(s)' "NOT READ BACK"
check '' "NOT READ BACK"
check $'ENV=[]' "NOT READ BACK"

if [ $fails -ne 0 ]; then echo "teams_desktop.sh: $fails failed"; exit 1; fi
echo "teams_desktop.sh: all passed"
