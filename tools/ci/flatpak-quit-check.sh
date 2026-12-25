#!/bin/sh
# SPDX-FileCopyrightText: Copyright the OST contributors
# SPDX-License-Identifier: MIT
# flatpak-quit-check.sh [--seconds N] [--log FILE] [--app ID] [-- FLATPAK-RUN-OPTIONS...]:
# the installed Flatpak OST starts, is still running after N seconds (default 30),
# quits the way a user's quit does, and leaves no process behind (TASK-0826).
#
# OST is started with `flatpak run --user FLATPAK-RUN-OPTIONS... ID`, its output in FILE
# (default: a temporary file). It's stopped by SIGTERM to ost-desktop's own pid, which
# quits through OST's teardown (#706), never by the `flatpak run` pid (that only ends
# the outer bwrap and leaves OST running) or `flatpak kill` (SIGKILL to the sandbox's
# pid 1: the portal's zygote sandboxes are then left running for good, bubblewrap
# https://github.com/containers/bubblewrap/issues/855).
#
# Afterwards nothing of that run may be left: none of the processes the run had
# (ost-desktop, the sandbox's bwraps, Qt WebEngine's zygotes and renderers), no
# `flatpak ps` instance of ID, and no new portal zygote sandbox (a child of
# flatpak-portal running QtWebEngineProcess, where the session has the portal).
# Whatever is left is listed and then stopped by its pid.
#
# Exit status: 0 clean; 1 something was left; 2 OST didn't start, or exited before
# N seconds. Needs /proc; no pgrep (the release job's container has none).
set -u
APP=io.github.RandyNorthrup.ost
SECONDS_UP=30
LOG=""
while [ $# -gt 0 ]; do
  case "$1" in
    --seconds) SECONDS_UP=$2; shift 2 ;;
    --log) LOG=$2; shift 2 ;;
    --app) APP=$2; shift 2 ;;
    --) shift; break ;;
    *) echo "flatpak-quit-check: unknown option $1" >&2; exit 2 ;;
  esac
done
[ -n "$LOG" ] || LOG=$(mktemp)

# pid ppid, for every process (from /proc/*/stat: the name in parentheses may hold spaces)
table() {
  for s in /proc/[0-9]*/stat; do
    sed -n 's/^\([0-9]*\) (.*) [A-Za-z] \([0-9]*\) .*/\1 \2/p' "$s" 2>/dev/null
  done
}
# the descendants of pid $1 (from one table)
descendants() {
  table > "$T/table"
  awk -v root="$1" '{ kids[$2] = kids[$2] " " $1 }
    END { n = split(kids[root], q, " "); while (n > 0) { p = q[n--]; print p; m = split(kids[p], k, " "); for (i = 1; i <= m; i++) q[++n] = k[i] } }' "$T/table"
}
comm_of() { cat "/proc/$1/comm" 2>/dev/null; }
args_of() { tr '\0' ' ' < "/proc/$1/cmdline" 2>/dev/null; }
alive() { [ -d "/proc/$1" ] && ! grep -q '^State:.*Z' "/proc/$1/status" 2>/dev/null; }
# a process's start time (clock ticks since boot): with its pid, a name no later process reuses
started() { sed 's/^.*) //' "/proc/$1/stat" 2>/dev/null | awk '{ print $20 }'; }
# pid:start for each pid given
stamp() { for p in "$@"; do s=$(started "$p") && [ -n "$s" ] && echo "$p:$s"; done; }
# the same process still running: pid:start
still() { alive "${1%%:*}" && [ "$(started "${1%%:*}")" = "${1#*:}" ]; }
# the portal's zygote sandboxes: children of flatpak-portal whose command runs QtWebEngineProcess
portal_sandboxes() {
  for c in /proc/[0-9]*/comm; do
    [ "$(cat "$c" 2>/dev/null)" = flatpak-portal ] || continue
    pp=${c#/proc/}; pp=${pp%/comm}
    for p in $(descendants "$pp"); do
      case "$(args_of "$p")" in bwrap*QtWebEngineProcess*) echo "$p" ;; esac
    done
  done
}

T=$(mktemp -d)
trap 'rm -r "$T"' EXIT
before=$(portal_sandboxes | sort)

flatpak run --user "$@" "$APP" > "$LOG" 2>&1 &
run=$!
ost=""
i=0
while [ $i -lt 60 ] && [ -z "$ost" ]; do
  sleep 1; i=$((i + 1))
  for p in $(descendants "$run"); do [ "$(comm_of "$p")" = ost-desktop ] && { ost=$p; break; }; done
  alive "$run" || break
done
if [ -z "$ost" ]; then
  echo "flatpak-quit-check: no ost-desktop under flatpak run ($run) after ${i}s"
  alive "$run" && kill "$run"
  exit 2
fi
echo "flatpak-quit-check: flatpak run $run, ost-desktop $ost; waiting ${SECONDS_UP}s"
sleep "$SECONDS_UP"
if ! alive "$ost"; then
  echo "flatpak-quit-check: ost-desktop exited before ${SECONDS_UP}s"
  exit 2
fi

# The run's processes just before the quit, and the portal sandboxes it started (pid:start).
# shellcheck disable=SC2046 # (word splitting of the pid lists is meant)
procs=$(stamp $(descendants "$run"))
ours=""
for p in $(portal_sandboxes | sort); do
  echo "$before" | grep -qx "$p" || ours="$ours $(stamp "$p")"
done
echo "flatpak-quit-check: before the quit: $(echo "$procs" | wc -w) process(es) under flatpak run, portal zygote sandbox(es):${ours:- none}"
kill -TERM "$ost"
i=0
while [ $i -lt 30 ] && alive "$run"; do sleep 1; i=$((i + 1)); done
sleep 5   # (the portal's sandboxes end after the app's zygotes)

left=""
for p in $procs $ours; do still "$p" && left="$left ${p%%:*}"; done
inst=$(flatpak ps --columns=instance,application 2>/dev/null | awk -v a="$APP" '$2 == a { print $1 }')
alive "$run" && left="$left $run"
if [ -z "$left" ] && [ -z "$inst" ]; then
  echo "flatpak-quit-check: clean: OST quit in ${i}s and left nothing"
  exit 0
fi
echo "flatpak-quit-check: LEFT after the quit (${i}s, +5s):"
for p in $left; do echo "  $p $(comm_of "$p"): $(args_of "$p" | cut -c1-120)"; done
[ -n "$inst" ] && echo "  flatpak ps: instance(s) $inst of $APP"
# stop them, by pid
for p in $left; do alive "$p" && kill -TERM "$p" 2>/dev/null; done
sleep 3
for p in $left; do alive "$p" && kill -KILL "$p" 2>/dev/null; done
exit 1
