#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# SIGTERM quits OST through its teardown (TASK-0864): a test-harness
# ost-desktop with Qt WebEngine's page open (--quit-signal-test, the
# --check-web page staying open) gets SIGTERM, as from a session logging
# out or kill <pid>. It must exit 0 after its teardown's "quit: web views
# and profiles closed" line, with Qt WebEngine's zygote and renderer gone
# (killed outright, OST skipped its whole teardown).
#
#   sh tools/ci/quit-signal-test.sh [ost-desktop binary]
set -u
bin=${1:-target/debug/ost-desktop}
d=$(mktemp -d)
mkdir -m 700 "$d/run"
env HOME="$d" XDG_RUNTIME_DIR="$d/run" XDG_CONFIG_HOME="$d/config" XDG_STATE_HOME="$d/state" \
  XDG_CACHE_HOME="$d/cache" XDG_DATA_HOME="$d/data" BROWSER=/bin/true RUST_LOG=info \
  QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QTWEBENGINE_DISABLE_SANDBOX=1 \
  "$bin" --quit-signal-test > "$d/out" 2>&1 &
pid=$!
fail() { echo "error: $1" >&2; cat "$d/out" >&2; kill -KILL "$pid" 2>/dev/null; rm -rf "$d"; exit 1; }
i=0
until grep -q 'check-web: staying' "$d/out"; do
  kill -0 "$pid" 2>/dev/null || fail "ost-desktop ended before its page opened"
  i=$((i + 1)); [ $i -lt 240 ] || fail "no page after 120 s"
  sleep 0.5
done
grep 'check-web: ok' "$d/out"
# Its Qt WebEngine processes (zygote, renderer), by parent, before the signal.
web() { ps -eo pid=,ppid=,args= | awk -v root="$1" '{p[$1]=$2; a[$1]=$0} END {for (x in p) if (a[x] ~ /QtWebEngineProcess/) {y=x; while ((y in p) && y!=root && y>1) y=p[y]; if (y==root) print x}}'; }
before=$(web "$pid")
[ -n "$before" ] || fail "no QtWebEngineProcess under ost-desktop ($pid)"
echo "QtWebEngineProcess before SIGTERM: $(echo "$before" | tr "\n" " ")"
kill -TERM "$pid"
i=0
while kill -0 "$pid" 2>/dev/null; do
  i=$((i + 1)); [ $i -lt 60 ] || fail "ost-desktop still running 30 s after SIGTERM"
  sleep 0.5
done
wait "$pid"; status=$?
[ "$status" = 0 ] || fail "ost-desktop exited $status after SIGTERM, not 0"
log=$(cat "$d/out" "$d"/state/ost/*.log 2>/dev/null)
echo "$log" | grep 'quit: web views and profiles closed' || fail "no teardown line: SIGTERM didn't quit through the teardown"
# Chromium's processes end once the browser's side is gone; give them up
# to 15 s. One that has ended but isn't reaped (a zombie: a container's
# PID 1 that doesn't reap orphans, as CI's) counts as ended.
left=""
i=0
while :; do
  left=""
  for p in $before; do
    [ "$(cat "/proc/$p/comm" 2>/dev/null)" = QtWebEngineProc ] || continue
    [ "$(sed -n 's/^State:[[:space:]]*\([A-Z]\).*/\1/p' "/proc/$p/status" 2>/dev/null)" = Z ] && continue
    left="$left $p:$(tr '\0' ' ' < "/proc/$p/cmdline" | grep -o -- '--type=[a-z-]*')"
  done
  [ -z "$left" ] && break
  i=$((i + 1)); [ $i -lt 30 ] || fail "QtWebEngineProcess outlived ost-desktop by 15 s:$left"
  sleep 0.5
done
echo "SIGTERM: ost-desktop quit through its teardown (exit 0), and its Qt WebEngine processes ended"
rm -rf "$d"
