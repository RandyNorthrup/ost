#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# Tests for tools/ci/flatpak-quit-check.sh with a fake `flatpak` (TASK-0826): an OST
# that quits cleanly passes, one that leaves a process behind fails (and the process is
# stopped), and one that exits early or never starts is an error.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d)
trap 'rm -r "$t"' EXIT
fails=0
mkdir -p "$t/bin" "$t/app" "$t/tmp"
# (The checks' own files go here, to count what they leave.)
TMPDIR=$t/tmp; export TMPDIR

# The fake app, run as "ost-desktop" (its process name): FAKE_MODE says how it behaves.
cat >"$t/app/ost-desktop" <<'EOF'
#!/bin/sh
case "$FAKE_MODE" in
  early) exit 0 ;;
  leftover)
    # a helper that outlives the app (a zygote whose sandbox stays): stopped only by SIGKILL
    sh -c 'trap "" TERM; echo $$ > "$FAKE_DIR/helper.pid"; while :; do sleep 1; done' &
    ;;
  clean) sh -c 'while :; do sleep 1; done' & helper=$! ;;
esac
trap 'kill ${helper:-} 2>/dev/null; exit 0' TERM
while :; do sleep 1; done
EOF
chmod +x "$t/app/ost-desktop"
# The fake flatpak: `run ... APP` starts the app under a wrapper process (the outer bwrap),
# `ps` lists no instance.
cat >"$t/bin/flatpak" <<EOF
#!/bin/sh
case "\$1" in
  run) [ "\$FAKE_MODE" = none ] && exec sleep 3
       "$t/app/ost-desktop" & wait ;;
  ps) exit 0 ;;
esac
EOF
chmod +x "$t/bin/flatpak"

expect() { # expect <status> <mode>
  if PATH="$t/bin:$PATH" FAKE_MODE=$2 FAKE_DIR=$t sh "$here/flatpak-quit-check.sh" --seconds 1 --app test.App >"$t/out" 2>&1; then
    got=0
  else
    got=$?
  fi
  if [ "$got" != "$1" ]; then echo "FAIL: $2 gave $got, expected $1"; cat "$t/out"; fails=1; else echo "ok: $2 -> $got"; fi
}

expect 0 clean
expect 1 leftover
grep -q 'LEFT after the quit' "$t/out" || { echo "FAIL: leftover: no LEFT report"; fails=1; }
pid=$(cat "$t/helper.pid")
sleep 1
# (a zombie is stopped too: in a CI container nobody may reap it)
if [ -d "/proc/$pid" ] && ! grep -q '^State:.*Z' "/proc/$pid/status" 2>/dev/null; then
  echo "FAIL: the leftover helper $pid is still running"; kill -KILL "$pid"; fails=1
else
  echo "ok: the leftover was stopped"
fi
expect 2 early
expect 2 none
if [ -z "$(ls "$t/tmp")" ]; then echo "ok: no temporary file left"; else echo "FAIL: left behind: $(ls "$t/tmp")"; fails=1; fi

[ "$fails" = 0 ] && echo "all passed"
exit "$fails"
